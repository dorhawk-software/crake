//! The helper's end: say Hello and the VPN's state on the first stream
//! (again whenever it changes), and serve each stream craked opens.

use std::sync::Arc;
use std::time::Duration;

use crake_proto::link::{Hello, Vpn};
use futures::future::poll_fn;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::sync::watch;
use tokio_util::compat::{FuturesAsyncReadCompatExt, TokioAsyncReadCompatExt};

use crate::{Error, flow, frames};

/// Serves craked over `io` until craked ends the link. Each connection
/// gets `wait` before it counts as no answer; `vpn` is the VPN's state as
/// it changes.
pub async fn serve<T>(
    io: T,
    hello: Hello,
    vpn: watch::Receiver<Vpn>,
    wait: Duration,
) -> Result<(), Error>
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
        let said = say(&mut first, &hello, vpn).await;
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

/// The Hello, then the VPN's state now and at each change, until nobody
/// watches it any more or the link is gone.
async fn say<W: AsyncWrite + Unpin>(
    first: &mut W,
    hello: &Hello,
    mut vpn: watch::Receiver<Vpn>,
) -> Result<(), Error> {
    frames::write_message(first, hello).await?;
    loop {
        let now = vpn.borrow_and_update().clone();
        frames::write_message(first, &now).await?;
        if vpn.changed().await.is_err() {
            return Ok(());
        }
    }
}
