//! ipstack 1.0.1 sends its FIN only once everything it sent is acknowledged,
//! and an acknowledgement wakes its writer, not a waiting shutdown: a link
//! that ends while its last bytes are still in flight would never close the
//! app's connection. This asks the shutdown again on a short beat until it
//! goes through.

use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::time::Sleep;

/// How often a waiting shutdown is asked again.
const AGAIN_AFTER: Duration = Duration::from_millis(20);

pub struct Closing<T> {
    inner: T,
    again: Option<Pin<Box<Sleep>>>,
}

impl<T> Closing<T> {
    pub fn new(inner: T) -> Self {
        Self { inner, again: None }
    }
}

impl<T: AsyncRead + Unpin> AsyncRead for Closing<T> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

impl<T: AsyncWrite + Unpin> AsyncWrite for Closing<T> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        // practices-allow types: AsyncWrite's own signature: the bytes to send
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        let this = &mut *self;
        if let Poll::Ready(done) = Pin::new(&mut this.inner).poll_shutdown(cx) {
            this.again = None;
            return Poll::Ready(done);
        }
        let again = this
            .again
            .get_or_insert_with(|| Box::pin(tokio::time::sleep(AGAIN_AFTER)));
        if again.as_mut().poll(cx).is_ready() {
            again
                .as_mut()
                .reset(tokio::time::Instant::now() + AGAIN_AFTER);
            cx.waker().wake_by_ref();
        }
        Poll::Pending
    }
}
