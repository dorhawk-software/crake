//! ipstack's device: packets in from the gate, packets out to Crake's own
//! device. One packet per read, one per write, as a tun device gives them.

use std::pin::Pin;
use std::task::{Context, Poll};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::sync::mpsc;

use super::gate::Packet;

pub struct Pipe {
    pub from_gate: mpsc::UnboundedReceiver<Packet>,
    pub to_device: mpsc::UnboundedSender<Packet>,
}

impl AsyncRead for Pipe {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        match self.from_gate.poll_recv(cx) {
            Poll::Ready(Some(Packet(bytes))) => {
                // ipstack reads with a buffer of the device's MTU; the device
                // gives nothing longer.
                buf.put_slice(&bytes);
                Poll::Ready(Ok(()))
            }
            // The engine is ending and drops the stack: nothing more comes.
            Poll::Ready(None) | Poll::Pending => Poll::Pending,
        }
    }
}

impl AsyncWrite for Pipe {
    fn poll_write(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
        // practices-allow types: AsyncWrite's own signature: a packet's bytes
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        let sent = self.to_device.send(Packet(buf.to_vec()));
        Poll::Ready(
            sent.map(|()| buf.len())
                .map_err(|_| std::io::ErrorKind::BrokenPipe.into()),
        )
    }

    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}
