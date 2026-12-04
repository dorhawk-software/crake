//! One flow, on its own stream: craked's [`Open`], this end's [`Opened`],
//! then the connection's bytes, or its datagrams in frames.

use std::io::ErrorKind;
use std::net::SocketAddr;
use std::time::Duration;

use crake_proto::line::Direct;
use crake_proto::link::frame::{self, Frame};
use crake_proto::link::{Open, Opened, Sentence, Via};
use tokio::io::{AsyncRead, AsyncWrite};

use crate::{Error, bind, frames};

/// How long a connection may take before it counts as no answer. craked
/// gives up sooner when it waits less (it closes the stream); this is
/// about as long as an app waits for a connection.
pub const NO_ANSWER_AFTER: Duration = Duration::from_secs(20);

/// The longest datagram read from the VPN side; what a frame carries.
const DATAGRAM: usize = frame::MAX_DATAGRAM;

/// Serves one stream until either side is done with it.
pub async fn serve<S: AsyncRead + AsyncWrite + Unpin>(
    mut stream: S,
    via: &Via,
    wait: Duration,
) -> Result<(), Error> {
    let Some(open) = frames::read_message::<Open, _>(&mut stream).await? else {
        return Ok(());
    };
    match open {
        Open::Tcp { to } => tcp(stream, via, to, wait).await,
        Open::Udp { to } => udp(stream, via, to).await,
    }
}

async fn tcp<S: AsyncRead + AsyncWrite + Unpin>(
    mut stream: S,
    via: &Via,
    to: SocketAddr,
    wait: Duration,
) -> Result<(), Error> {
    let tried = match bind::tcp(via, to) {
        Ok(socket) => tokio::time::timeout(wait, socket.connect(to)).await,
        Err(e) => return answer_failed(&mut stream, &e).await,
    };
    let mut connection = match tried {
        Ok(Ok(connection)) => connection,
        Ok(Err(e)) => return frames::write_message(&mut stream, &not_connected(&e)).await,
        Err(_) => return frames::write_message(&mut stream, &Opened::no_answer(wait)).await,
    };
    frames::write_message(&mut stream, &Opened::Connected).await?;
    tokio::io::copy_bidirectional(&mut stream, &mut connection)
        .await
        .map(drop)
        .map_err(Error::Io)
}

/// How a connection that failed failed, as craked's probing reads it.
fn not_connected(e: &std::io::Error) -> Opened {
    match e.kind() {
        // A reset during the handshake is the host saying no as well (macOS
        // answers a full queue so; Linux drops the SYN).
        ErrorKind::ConnectionRefused | ErrorKind::ConnectionReset => Opened::Not {
            how: Direct::Refused,
        },
        ErrorKind::HostUnreachable | ErrorKind::NetworkUnreachable => Opened::Not {
            how: Direct::Unreachable,
        },
        _ => Opened::Failed {
            why: Sentence(e.to_string()),
        },
    }
}

async fn answer_failed<S: AsyncWrite + Unpin>(stream: &mut S, e: &Error) -> Result<(), Error> {
    frames::write_message(
        stream,
        &Opened::Failed {
            why: Sentence(e.to_string()),
        },
    )
    .await
}

async fn udp<S: AsyncRead + AsyncWrite + Unpin>(
    mut stream: S,
    via: &Via,
    to: SocketAddr,
) -> Result<(), Error> {
    let socket = match bind::udp(via, to).await {
        Ok(socket) => socket,
        Err(e) => return answer_failed(&mut stream, &e).await,
    };
    frames::write_message(&mut stream, &Opened::Connected).await?;
    // practices-allow types: tokio's split hands its two halves over as a pair
    let (mut from_craked, mut to_craked) = tokio::io::split(stream);
    let out = async {
        while let Some(datagram) = frames::read(&mut from_craked, DATAGRAM).await? {
            socket.send(&datagram).await.map_err(Error::Io)?;
        }
        Ok::<(), Error>(())
    };
    let back = async {
        let mut buf = vec![0u8; DATAGRAM];
        loop {
            let got = socket.recv(&mut buf).await.map_err(Error::Io)?;
            let framed = Frame::of(&buf[..got]).map_err(Error::Link)?;
            frames::write(&mut to_craked, &framed).await?;
        }
    };
    // The flow ends when craked closes its side; the answers stop with it.
    tokio::select! {
        done = out => done,
        failed = back => failed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_a_connection_failed_as_probing_reads_it() {
        let as_read = |kind: ErrorKind| not_connected(&std::io::Error::from(kind));
        for refused in [ErrorKind::ConnectionRefused, ErrorKind::ConnectionReset] {
            assert_eq!(
                as_read(refused),
                Opened::Not {
                    how: Direct::Refused
                }
            );
        }
        for unreachable in [ErrorKind::HostUnreachable, ErrorKind::NetworkUnreachable] {
            assert_eq!(
                as_read(unreachable),
                Opened::Not {
                    how: Direct::Unreachable
                }
            );
        }
        assert_eq!(
            as_read(ErrorKind::PermissionDenied),
            Opened::Failed {
                why: Sentence(std::io::Error::from(ErrorKind::PermissionDenied).to_string())
            }
        );
    }
}
