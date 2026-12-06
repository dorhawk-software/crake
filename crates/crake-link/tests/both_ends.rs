//! Both ends of the link against each other over an in-memory stream, with
//! real servers on this machine's loopback standing in for the VPN's hosts.

use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use crake_link::{Error, Session, Started, frames};
use crake_proto::line::Direct;
use crake_proto::link::frame::{Frame, MAX_DATAGRAM, message};
use crake_proto::link::{
    Device, Hello, Helper, Inside, LinkError, Open, Opened, Sentence, VERSION, Via, Vpn,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, UdpSocket};
use tokio::sync::watch;

/// What the stream between the two ends buffers.
const PIPE: usize = 64 * 1024;
/// How long a connection may take in these tests: past the 2 s Windows
/// takes to say a closed port is refused (CI, 2026-12-04: a 2 s wait read
/// it as no answer).
const WAIT: Duration = Duration::from_secs(5);

fn loopback() -> Via {
    Via::Source {
        address: IpAddr::from([127, 0, 0, 1]),
    }
}

fn hello(via: Via) -> Hello {
    Hello {
        version: VERSION,
        helper: Helper("crake-link test".into()),
        via,
    }
}

/// The VPN up on loopback.
fn inside() -> Inside {
    Inside {
        addresses: vec![IpAddr::from([127, 0, 0, 1])],
        dns: vec![],
        domains: vec![],
        gateways: vec![],
    }
}

/// A VPN that is up and stays so.
fn up() -> watch::Receiver<Vpn> {
    watch::channel(Vpn::Up(inside())).1
}

/// A helper serving `via`, and craked's session with it.
async fn linked(via: Via) -> Started {
    let (here, there) = tokio::io::duplex(PIPE);
    tokio::spawn(crake_link::serve(there, hello(via), up(), WAIT));
    Session::start(here).await.expect("the link starts")
}

async fn echo_server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut conn, _) = listener.accept().await.unwrap();
        let mut got = Vec::new();
        conn.read_to_end(&mut got).await.unwrap();
        conn.write_all(&got).await.unwrap();
        conn.write_all(b" back").await.unwrap();
    });
    at
}

#[tokio::test]
async fn the_hello_comes_first() {
    let mut started = linked(loopback()).await;
    assert_eq!(started.hello, hello(loopback()));
    let said = started.vpn.wait_for(|v| *v != Vpn::Down).await.unwrap();
    assert_eq!(*said, Vpn::Up(inside()));
}

/// Signed in later, signed out, in again: craked hears each, with what
/// the VPN is while it's up.
#[tokio::test]
async fn the_vpn_s_state_follows_it() {
    let (here, there) = tokio::io::duplex(PIPE);
    let (vpn, watched) = watch::channel(Vpn::Down);
    tokio::spawn(crake_link::serve(there, hello(loopback()), watched, WAIT));
    let mut started = Session::start(here).await.unwrap();
    let within = Duration::from_secs(5);
    let heard = |want: Vpn| {
        let mut said = started.vpn.clone();
        async move {
            tokio::time::timeout(within, said.wait_for(|v| *v == want))
                .await
                .expect("craked heard the VPN's state within 5 s")
                .unwrap();
        }
    };
    heard(Vpn::Down).await;
    vpn.send(Vpn::Up(inside())).unwrap();
    heard(Vpn::Up(inside())).await;
    vpn.send(Vpn::Down).unwrap();
    heard(Vpn::Down).await;
    // The helper gone: craked's watch ends with the link.
    drop(vpn);
    let ended = tokio::time::timeout(within, async {
        while started.vpn.changed().await.is_ok() {}
    })
    .await;
    assert!(ended.is_ok(), "craked's watch outlived the helper's");
}

#[tokio::test]
async fn a_connection_carries_bytes_both_ways_and_closes_halfway() {
    let started = linked(loopback()).await;
    let to = echo_server().await;
    let mut flow = started.session.open(Open::Tcp { to }).await.unwrap();
    assert_eq!(flow.opened, Opened::Connected);
    flow.stream.write_all(b"hi").await.unwrap();
    // Closing this way only: the server hears the end, then answers.
    flow.stream.shutdown().await.unwrap();
    let mut answer = String::new();
    flow.stream.read_to_string(&mut answer).await.unwrap();
    assert_eq!(answer, "hi back");
}

#[tokio::test]
async fn several_flows_at_once() {
    let started = linked(loopback()).await;
    let (a, b) = (echo_server().await, echo_server().await);
    let mut first = started.session.open(Open::Tcp { to: a }).await.unwrap();
    let mut second = started.session.open(Open::Tcp { to: b }).await.unwrap();
    for (flow, said) in [(&mut second, "two"), (&mut first, "one")] {
        flow.stream.write_all(said.as_bytes()).await.unwrap();
        flow.stream.shutdown().await.unwrap();
    }
    for (flow, said) in [(&mut first, "one back"), (&mut second, "two back")] {
        let mut answer = String::new();
        flow.stream.read_to_string(&mut answer).await.unwrap();
        assert_eq!(answer, said);
    }
}

/// A port nothing listens on, which no parallel test can be handed: below
/// the ranges a bind to port 0 draws from (Linux's from 32768, macOS's
/// from 49152). Until 2026-12-06 a listener on port 0 was bound and
/// dropped, and a parallel test's echo server once got the freed port (CI
/// run 47643837831: Connected). Kept bound instead, the port answers
/// nothing on macOS rather than refusing.
fn closed_port() -> std::net::SocketAddr {
    (20_000..30_000)
        .find_map(|port| std::net::TcpListener::bind(("127.0.0.1", port)).ok())
        .expect("a free port below the ephemeral ranges")
        .local_addr()
        .unwrap()
}

#[tokio::test]
async fn a_refused_connection_is_refused() {
    let started = linked(loopback()).await;
    let to = closed_port();
    let flow = started.session.open(Open::Tcp { to }).await.unwrap();
    assert_eq!(
        flow.opened,
        Opened::Not {
            how: Direct::Refused
        }
    );
}

#[tokio::test]
async fn an_address_the_vpn_has_no_family_for_isnt_tried() {
    let started = linked(loopback()).await;
    let to: SocketAddr = "[::1]:443".parse().unwrap();
    let flow = started.session.open(Open::Tcp { to }).await.unwrap();
    assert_eq!(
        flow.opened,
        Opened::Failed {
            why: Sentence("The VPN inside has no IPv6 address.".into())
        }
    );
}

#[tokio::test]
async fn datagrams_go_and_come_back_in_frames() {
    let started = linked(loopback()).await;
    let server = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let to = server.local_addr().unwrap();
    tokio::spawn(async move {
        let mut buf = [0u8; 64];
        for _ in 0..2 {
            let (got, from) = server.recv_from(&mut buf).await.unwrap();
            let mut answer = buf[..got].to_vec();
            answer.extend_from_slice(b" back");
            server.send_to(&answer, from).await.unwrap();
        }
    });
    let mut flow = started.session.open(Open::Udp { to }).await.unwrap();
    assert_eq!(flow.opened, Opened::Connected);
    for said in ["ping", "again"] {
        frames::write(&mut flow.stream, &Frame::of(said.as_bytes()).unwrap())
            .await
            .unwrap();
        let back = frames::read(&mut flow.stream, MAX_DATAGRAM)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(back, format!("{said} back").as_bytes());
    }
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_device_is_kept_to() {
    let started = linked(Via::Device {
        name: Device("lo".into()),
    })
    .await;
    let to = echo_server().await;
    let flow = started.session.open(Open::Tcp { to }).await.unwrap();
    assert_eq!(flow.opened, Opened::Connected);
}

#[cfg(not(target_os = "linux"))]
#[tokio::test]
async fn a_device_is_kept_to_only_on_linux() {
    let started = linked(Via::Device {
        name: Device("lo0".into()),
    })
    .await;
    let to = echo_server().await;
    let flow = started.session.open(Open::Tcp { to }).await.unwrap();
    assert_eq!(
        flow.opened,
        Opened::Failed {
            why: Sentence("crake-link keeps to a device only on Linux.".into())
        }
    );
}

#[tokio::test]
async fn another_version_is_refused_before_anything_is_opened() {
    let (here, there) = tokio::io::duplex(PIPE);
    let mut newer = hello(loopback());
    newer.version = VERSION + 1;
    tokio::spawn(crake_link::serve(there, newer, up(), WAIT));
    let Err(Error::Link(refused)) = Session::start(here).await.map(|s| s.hello) else {
        panic!("a newer helper was let in");
    };
    assert_eq!(
        refused,
        LinkError::Version {
            theirs: VERSION + 1,
            helper: Helper("crake-link test".into())
        }
    );
}

#[tokio::test]
async fn a_helper_that_goes_away_ends_the_link() {
    let (here, there) = tokio::io::duplex(PIPE);
    let helper = tokio::spawn(crake_link::serve(there, hello(loopback()), up(), WAIT));
    let started = Session::start(here).await.unwrap();
    helper.abort();
    let _ = helper.await;
    let to = echo_server().await;
    let opened = started.session.open(Open::Tcp { to }).await;
    assert!(
        matches!(opened, Err(Error::Ended | Error::Session(_) | Error::Io(_))),
        "{:?}",
        opened.map(|f| f.opened)
    );
}

#[tokio::test]
async fn a_stream_that_isnt_a_link_says_so() {
    let (mut here, there) = tokio::io::duplex(PIPE);
    let helper = tokio::spawn(crake_link::serve(there, hello(loopback()), up(), WAIT));
    here.write_all(
        message(&Open::Tcp {
            to: "127.0.0.1:1".parse().unwrap(),
        })
        .bytes(),
    )
    .await
    .unwrap();
    let ended = helper.await.unwrap();
    let Err(Error::Session(broke)) = ended else {
        panic!("{ended:?}");
    };
    assert!(!broke.to_string().is_empty());
}

#[cfg(target_os = "linux")]
/// A listener that never accepts, its queue already full. Linux drops the
/// next SYN, as a host that doesn't answer does (macOS resets it, or not:
/// it isn't tested there).
fn full_listener() -> (socket2::Socket, Vec<std::net::TcpStream>, SocketAddr) {
    let listener =
        socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::STREAM, None).unwrap();
    listener
        .bind(&SocketAddr::from(([127, 0, 0, 1], 0)).into())
        .unwrap();
    listener.listen(0).unwrap();
    let at = listener.local_addr().unwrap().as_socket().unwrap();
    let mut queued = Vec::new();
    // Fill the queue until a connection no longer completes at once.
    while let Ok(conn) = std::net::TcpStream::connect_timeout(&at, Duration::from_millis(200)) {
        queued.push(conn);
    }
    (listener, queued, at)
}

#[cfg(target_os = "linux")]
async fn opened_with_a_full_queue(wait: Duration) -> Opened {
    let (here, there) = tokio::io::duplex(PIPE);
    tokio::spawn(crake_link::serve(there, hello(loopback()), up(), wait));
    let started = Session::start(here).await.unwrap();
    let (_listener, _queued, to) = full_listener();
    started.session.open(Open::Tcp { to }).await.unwrap().opened
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_host_that_doesnt_answer_is_no_answer_after_the_wait() {
    let short = Duration::from_millis(300);
    assert_eq!(
        opened_with_a_full_queue(short).await,
        Opened::no_answer(short)
    );
}
