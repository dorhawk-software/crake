//! Sockets that keep to the VPN: bound to its device, or to its address.

use std::net::SocketAddr;

use crake_proto::link::Via;
use socket2::{Domain, Protocol, Socket, Type};

use crate::{Error, Family};

/// A TCP socket for `to`, not yet connected.
pub fn tcp(via: &Via, to: SocketAddr) -> Result<tokio::net::TcpSocket, Error> {
    let socket = bound(via, to, Type::STREAM, Protocol::TCP)?;
    Ok(tokio::net::TcpSocket::from_std_stream(socket.into()))
}

/// A UDP socket that sends to `to` and hears only from it.
pub async fn udp(via: &Via, to: SocketAddr) -> Result<tokio::net::UdpSocket, Error> {
    let socket = bound(via, to, Type::DGRAM, Protocol::UDP)?;
    let socket = tokio::net::UdpSocket::from_std(socket.into()).map_err(Error::Io)?;
    socket.connect(to).await.map_err(Error::Io)?;
    Ok(socket)
}

fn bound(via: &Via, to: SocketAddr, kind: Type, protocol: Protocol) -> Result<Socket, Error> {
    let socket = Socket::new(Domain::for_address(to), kind, Some(protocol)).map_err(Error::Io)?;
    socket.set_nonblocking(true).map_err(Error::Io)?;
    let no_address = || Error::NoAddress {
        family: if to.is_ipv4() { Family::V4 } else { Family::V6 },
    };
    match via {
        Via::Device { name } => to_device(&socket, &name.0)?,
        // `serve` gives the VPN's address now; left `auto`, it has none.
        Via::Auto => return Err(no_address()),
        Via::Source { address } => {
            if address.is_ipv4() != to.is_ipv4() {
                return Err(no_address());
            }
            socket
                .bind(&SocketAddr::new(*address, 0).into())
                .map_err(Error::Io)?;
        }
    }
    Ok(socket)
}

#[cfg(target_os = "linux")]
fn to_device(socket: &Socket, name: &str) -> Result<(), Error> {
    socket.bind_device(Some(name.as_bytes())).map_err(Error::Io)
}

#[cfg(not(target_os = "linux"))]
fn to_device(_: &Socket, _: &str) -> Result<(), Error> {
    Err(Error::LinuxOnly)
}
