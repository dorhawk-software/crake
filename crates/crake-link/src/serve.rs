//! The helper's end: say Hello and the VPN's state on the first stream
//! (again whenever it changes), and serve each stream craked opens.

use std::time::Duration;

use crake_proto::link::{Hello, Via, Vpn};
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
    let via = hello.via.clone();
    let now = vpn.clone();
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
        let via = keeping(&via, &now.borrow());
        tokio::spawn(async move {
            if let Err(e) = flow::serve(stream.compat(), &via, wait).await {
                eprintln!("{e}");
            }
        });
    }
}

/// How a new connection keeps to the VPN: with `auto`, from the address
/// the VPN has now (none while it's down).
fn keeping(via: &Via, vpn: &Vpn) -> Via {
    match (via, vpn) {
        // Up has an address (`hello::vpn`).
        (Via::Auto, Vpn::Up(inside)) => Via::Source {
            address: inside.addresses[0],
        },
        _ => via.clone(),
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

#[cfg(test)]
mod tests {
    use std::net::IpAddr;

    use crake_proto::link::{Device, Inside};

    use super::*;

    fn up(address: IpAddr) -> Vpn {
        Vpn::Up(Inside {
            addresses: vec![address],
            dns: Vec::new(),
            domains: Vec::new(),
            gateways: Vec::new(),
        })
    }

    /// A client that came back with another address: the next connection
    /// leaves from the new one.
    #[test]
    fn auto_keeps_to_the_vpn_s_address_of_the_moment() {
        let ip = |a: &str| a.parse::<IpAddr>().unwrap();
        let source = |a: &str| Via::Source { address: ip(a) };
        assert_eq!(
            keeping(&Via::Auto, &up(ip("172.20.104.168"))),
            source("172.20.104.168")
        );
        assert_eq!(
            keeping(&Via::Auto, &up(ip("172.20.105.70"))),
            source("172.20.105.70")
        );
        assert_eq!(keeping(&Via::Auto, &Vpn::Down), Via::Auto);
        let tun0 = Via::Device {
            name: Device("tun0".into()),
        };
        assert_eq!(keeping(&tun0, &up(ip("10.40.255.7"))), tun0);
    }
}
