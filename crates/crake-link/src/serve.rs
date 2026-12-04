//! The helper's end: say Hello, then serve each stream craked opens.

use std::sync::Arc;
use std::time::Duration;

use crake_proto::link::Hello;
use futures::future::poll_fn;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio_util::compat::{FuturesAsyncReadCompatExt, TokioAsyncReadCompatExt};

use crate::{Error, flow, frames};

/// Serves craked over `io` until craked ends the link. Each connection
/// gets `wait` before it counts as no answer.
pub async fn serve<T>(io: T, hello: Hello, wait: Duration) -> Result<(), Error>
where
    T: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let mut link =
        yamux::Connection::new(io.compat(), yamux::Config::default(), yamux::Mode::Server);
    let first = poll_fn(|cx| link.poll_new_outbound(cx))
        .await
        .map_err(Error::Session)?;
    let via = Arc::new(hello.via.clone());
    tokio::spawn(async move {
        let mut first = first.compat();
        let said = frames::write_message(&mut first, &hello).await;
        if let Err(e) = said.and(first.shutdown().await.map_err(Error::Io)) {
            eprintln!("{e}");
        }
    });
    loop {
        let stream = match poll_fn(|cx| link.poll_next_inbound(cx)).await {
            Some(Ok(stream)) => stream,
            Some(Err(e)) => return Err(Error::Session(e)),
            None => return Ok(()),
        };
        let via = Arc::clone(&via);
        tokio::spawn(async move {
            if let Err(e) = flow::serve(stream.compat(), &via, wait).await {
                eprintln!("{e}");
            }
        });
    }
}
