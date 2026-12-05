//! The link's engine end to end, without an OS device: packets an app would
//! send on Crake's device go in on a channel, the engine carries them over a
//! real helper (`crake-link`, over an in-memory stream) to servers on this
//! machine's loopback, and what the app would get back comes out.

use std::net::SocketAddr;
use std::time::Duration;

use crake_link::Session;
use crake_proto::link::{Hello, Helper, Inside, VERSION, Via, Vpn};
use craked::link::gate::Packet;
use craked::link::{Device, Gone, Watch, run};
use etherparse::{PacketBuilder, SlicedPacket, TransportSlice};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, UdpSocket};
use tokio::sync::mpsc;

/// The app's address on Crake's device.
const APP: [u8; 4] = [10, 88, 0, 2];
/// The device's MTU.
const MTU: u16 = 1500;
/// How long the helper waits for a host: past the 2 s Windows takes to
/// say a closed port is refused.
const HOST_WAIT: Duration = Duration::from_secs(5);
/// How long a test waits for a packet that should come.
const SOON: Duration = Duration::from_secs(8);
/// The app's first sequence number.
const FIRST_SEQ: u32 = 1000;
/// Its receive window.
const WINDOW: u16 = 64240;
/// How long the app holds back its acknowledgement of the answer: past the
/// server's close, so the link ends while the answer is still in flight.
const LATE_ACK: Duration = Duration::from_millis(200);

// Every test is multi-threaded: a connection still carried when the test
// ends is dropped by the runtime's shutdown, and ipstack's stream then
// waits for its own task (block_in_place, block_on). A single thread is
// the one that would run that task: it waited for ever (CI's Mac, run
// 47440969231, six hours, 2026-12-04; here, every time).

/// The engine over a helper serving loopback; the app's side of the device.
async fn engine() -> App {
    let (here, there) = tokio::io::duplex(64 * 1024);
    let hello = Hello {
        version: VERSION,
        helper: Helper("crake-link test".into()),
        via: Via::Source {
            address: [127, 0, 0, 1].into(),
        },
    };
    let helper = tokio::spawn(crake_link::serve(there, hello, up(), HOST_WAIT));
    let started = Session::start(here).await.unwrap();
    let (send, read) = mpsc::channel(64);
    let (write, recv) = mpsc::unbounded_channel();
    let Watch { alive, gone } = Watch::default();
    let running = tokio::spawn(run(
        Device {
            read,
            write,
            mtu_bytes: MTU,
            alive,
        },
        started.session,
    ));
    App {
        send,
        recv,
        running,
        helper,
        gone,
    }
}

/// An app on this computer, speaking TCP in packets.
struct App {
    send: mpsc::Sender<Packet>,
    recv: mpsc::UnboundedReceiver<Packet>,
    /// The engine, until its device closes.
    running: tokio::task::JoinHandle<()>,
    /// The helper's end, until the link ends.
    helper: tokio::task::JoinHandle<Result<(), crake_link::Error>>,
    /// Told once the engine and every connection it carried are gone.
    gone: Gone,
}

/// A TCP segment the app got.
#[derive(Debug)]
struct Got {
    syn: bool,
    ack: bool,
    rst: bool,
    fin: bool,
    seq: u32,
    ack_number: u32,
    data: Vec<u8>,
}

/// A connection the app makes.
#[derive(Clone, Copy)]
struct Conn {
    from_port: u16,
    to: SocketAddr,
}

/// A segment the app sends: its sequence number and flags.
#[derive(Clone, Copy, Default)]
struct Flags {
    seq: u32,
    syn: bool,
    ack: Option<u32>,
    psh: bool,
    fin: bool,
}

impl App {
    /// Closes the device: the engine ends with it, and the link with the
    /// engine, whatever flow was still open (until 2026-12-05 a UDP flow
    /// kept the link, and the helper in the container, until it timed out:
    /// link_netns, CI run 47508648973, "the helper outlived its link").
    async fn closed(self) {
        let App {
            send,
            running,
            helper,
            gone,
            ..
        } = self;
        drop(send);
        tokio::time::timeout(SOON, running)
            .await
            .expect("the engine ended with its device")
            .expect("the engine ended without a panic");
        // None left for the runtime's shutdown to drop: ipstack's stream
        // would wait there for ever (CI run 47547346530).
        tokio::time::timeout(SOON, gone.all())
            .await
            .expect("every connection ended with the engine");
        tokio::time::timeout(SOON, helper)
            .await
            .expect("the link ended with the engine")
            .expect("the helper ended without a panic")
            .expect("the helper ended well");
    }

    async fn tcp(&self, conn: Conn, flags: Flags, data: &[u8]) {
        let SocketAddr::V4(to) = conn.to else {
            panic!("IPv4 only here")
        };
        let mut tcp = PacketBuilder::ipv4(APP, to.ip().octets(), 64).tcp(
            conn.from_port,
            to.port(),
            flags.seq,
            WINDOW,
        );
        if flags.syn {
            tcp = tcp.syn();
        }
        if let Some(n) = flags.ack {
            tcp = tcp.ack(n);
        }
        if flags.psh {
            tcp = tcp.psh();
        }
        if flags.fin {
            tcp = tcp.fin();
        }
        let mut bytes = Vec::new();
        tcp.write(&mut bytes, data).unwrap();
        self.send.send(Packet(bytes)).await.unwrap();
    }

    /// The next TCP segment that comes, or None within `wait`.
    async fn next(&mut self, wait: Duration) -> Option<Got> {
        loop {
            let Packet(bytes) = tokio::time::timeout(wait, self.recv.recv()).await.ok()??;
            let sliced = SlicedPacket::from_ip(&bytes).unwrap();
            if let Some(TransportSlice::Tcp(t)) = sliced.transport {
                return Some(Got {
                    syn: t.syn(),
                    ack: t.ack(),
                    rst: t.rst(),
                    fin: t.fin(),
                    seq: t.sequence_number(),
                    ack_number: t.acknowledgment_number(),
                    data: t.payload().to_vec(),
                });
            }
        }
    }
}

/// A server that answers "hi" with "hi back" and closes (one that reads
/// to the end first: `reads_to_the_end`, below).
async fn echo_server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut conn, _) = listener.accept().await.unwrap();
        let mut got = [0u8; 2];
        conn.read_exact(&mut got).await.unwrap();
        conn.write_all(&got).await.unwrap();
        conn.write_all(b" back").await.unwrap();
    });
    at
}

#[tokio::test(flavor = "multi_thread")]
async fn a_connection_goes_through_once_the_other_end_has_connected() {
    let mut app = engine().await;
    let conn = Conn {
        from_port: 50000,
        to: echo_server().await,
    };
    let syn = Flags {
        seq: FIRST_SEQ,
        syn: true,
        ..Flags::default()
    };
    app.tcp(conn, syn, b"").await;
    // Sent again before the answer: held, so one SYN-ACK only.
    app.tcp(conn, syn, b"").await;
    let syn_ack = app.next(SOON).await.expect("a SYN-ACK");
    assert!(syn_ack.syn && syn_ack.ack, "{syn_ack:?}");
    assert_eq!(syn_ack.ack_number, FIRST_SEQ + 1);
    let mut seq = FIRST_SEQ + 1;
    let mut theirs = syn_ack.seq.wrapping_add(1);
    let ack = |seq, n| Flags {
        seq,
        ack: Some(n),
        ..Flags::default()
    };
    app.tcp(conn, ack(seq, theirs), b"").await;
    let data = Flags {
        psh: true,
        ..ack(seq, theirs)
    };
    app.tcp(conn, data, b"hi").await;
    seq += 2;
    let mut answer = Vec::new();
    let mut their_fin = false;
    while !their_fin {
        let got = app.next(SOON).await.expect("the answer and the end");
        assert!(!got.rst, "{got:?}");
        if !got.data.is_empty() && got.seq == theirs {
            // ipstack used to close only when nothing was in flight, and
            // never looked again: the connection hung (link/closing.rs).
            tokio::time::sleep(LATE_ACK).await;
            answer.extend_from_slice(&got.data);
            theirs = theirs.wrapping_add(u32::try_from(got.data.len()).unwrap());
        }
        their_fin = got.fin;
        if got.fin {
            theirs = theirs.wrapping_add(1);
        }
        app.tcp(conn, ack(seq, theirs), b"").await;
    }
    let fin = Flags {
        fin: true,
        ..ack(seq, theirs)
    };
    app.tcp(conn, fin, b"").await;
    assert_eq!(answer, b"hi back");
    app.closed().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_refuses_is_refused_to_the_app() {
    let mut app = engine().await;
    let closed = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let conn = Conn {
        from_port: 50001,
        to: closed.local_addr().unwrap(),
    };
    drop(closed);
    let syn = Flags {
        seq: FIRST_SEQ,
        syn: true,
        ..Flags::default()
    };
    app.tcp(conn, syn, b"").await;
    let reset = app.next(SOON).await.expect("a reset");
    assert!(reset.rst && reset.ack && !reset.syn, "{reset:?}");
    assert_eq!(reset.ack_number, FIRST_SEQ + 1);
    // Nothing else came: no SYN-ACK from the stack.
    assert!(app.next(Duration::from_millis(300)).await.is_none());
    app.closed().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn datagrams_go_and_come_back() {
    let mut app = engine().await;
    let server = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let SocketAddr::V4(to) = server.local_addr().unwrap() else {
        unreachable!()
    };
    tokio::spawn(async move {
        let mut buf = [0u8; 64];
        let (got, from) = server.recv_from(&mut buf).await.unwrap();
        let mut answer = buf[..got].to_vec();
        answer.extend_from_slice(b" back");
        server.send_to(&answer, from).await.unwrap();
    });
    let mut bytes = Vec::new();
    PacketBuilder::ipv4(APP, to.ip().octets(), 64)
        .udp(50002, to.port())
        .write(&mut bytes, b"ping")
        .unwrap();
    app.send.send(Packet(bytes)).await.unwrap();
    let Packet(back) = tokio::time::timeout(SOON, app.recv.recv())
        .await
        .unwrap()
        .unwrap();
    let sliced = SlicedPacket::from_ip(&back).unwrap();
    let Some(TransportSlice::Udp(udp)) = sliced.transport else {
        panic!("not UDP");
    };
    assert_eq!(
        (udp.source_port(), udp.destination_port()),
        (to.port(), 50002)
    );
    assert_eq!(udp.payload(), b"ping back");
    app.closed().await;
}

/// A server that reads to the end before it answers "hi back", as one
/// for `nc -N` does, or an HTTP/1.0 server reading a body to its end.
async fn reads_to_the_end() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut conn, _) = listener.accept().await.unwrap();
        let mut got = Vec::new();
        conn.read_to_end(&mut got).await.unwrap();
        got.extend_from_slice(b" back");
        conn.write_all(&got).await.unwrap();
    });
    at
}

/// The app's sequence number and the next one it expects of the other end.
#[derive(Clone, Copy)]
struct Seqs {
    ours: u32,
    theirs: u32,
}

impl Seqs {
    const fn ack(self) -> Flags {
        Flags {
            seq: self.ours,
            ack: Some(self.theirs),
            syn: false,
            psh: false,
            fin: false,
        }
    }
}

impl App {
    /// SYN, SYN-ACK, ACK.
    async fn connected(&mut self, conn: Conn) -> Seqs {
        let syn = Flags {
            seq: FIRST_SEQ,
            syn: true,
            ..Flags::default()
        };
        self.tcp(conn, syn, b"").await;
        let syn_ack = self.next(SOON).await.expect("a SYN-ACK");
        assert!(syn_ack.syn && syn_ack.ack, "{syn_ack:?}");
        let seqs = Seqs {
            ours: FIRST_SEQ + 1,
            theirs: syn_ack.seq.wrapping_add(1),
        };
        self.tcp(conn, seqs.ack(), b"").await;
        seqs
    }

    /// What comes until the other end's FIN, each segment acknowledged.
    async fn answer(&mut self, conn: Conn, mut seqs: Seqs) -> Vec<u8> {
        let mut answer = Vec::new();
        loop {
            let got = self.next(SOON).await.expect("the answer and the end");
            assert!(!got.rst, "{got:?}");
            if got.seq == seqs.theirs {
                answer.extend_from_slice(&got.data);
                let len = u32::try_from(got.data.len()).unwrap();
                seqs.theirs = seqs.theirs.wrapping_add(len + u32::from(got.fin));
            }
            self.tcp(conn, seqs.ack(), b"").await;
            if got.fin {
                return answer;
            }
        }
    }
}

/// The app sends its request, then closes its side and waits for the
/// answer (`nc -N`; shutdown(SHUT_WR)): the server, reading to the end,
/// answers only then. ipstack 1.0.1 answered the app's FIN with its own
/// at once and took nothing more from the server: the app got nothing.
#[tokio::test(flavor = "multi_thread")]
async fn the_answer_comes_after_the_app_closed_its_side() {
    let mut app = engine().await;
    let conn = Conn {
        from_port: 50003,
        to: reads_to_the_end().await,
    };
    let mut seqs = app.connected(conn).await;
    let data = Flags {
        psh: true,
        ..seqs.ack()
    };
    app.tcp(conn, data, b"hi").await;
    seqs.ours += 2;
    let fin = Flags {
        fin: true,
        ..seqs.ack()
    };
    app.tcp(conn, fin, b"").await;
    seqs.ours += 1;
    let answer = app.answer(conn, seqs).await;
    assert_eq!(
        String::from_utf8_lossy(&answer),
        "hi back",
        "the server's answer after the app's FIN didn't reach the app"
    );
    app.closed().await;
}

/// The same with the request and the FIN in one segment, as a small
/// request often goes: ipstack 1.0.1 dropped such a segment whole.
#[tokio::test(flavor = "multi_thread")]
async fn a_request_that_carries_the_fin_is_answered() {
    let mut app = engine().await;
    let conn = Conn {
        from_port: 50004,
        to: reads_to_the_end().await,
    };
    let mut seqs = app.connected(conn).await;
    let last = Flags {
        psh: true,
        fin: true,
        ..seqs.ack()
    };
    app.tcp(conn, last, b"hi").await;
    seqs.ours += 3;
    let answer = app.answer(conn, seqs).await;
    assert_eq!(
        String::from_utf8_lossy(&answer),
        "hi back",
        "a request sent with its FIN wasn't carried, or its answer didn't come back"
    );
    app.closed().await;
}

/// The VPN inside, up from the start (nothing to tell about it).
fn up() -> tokio::sync::watch::Receiver<Vpn> {
    tokio::sync::watch::channel(Vpn::Up(Inside {
        addresses: vec![],
        dns: vec![],
        domains: vec![],
        gateways: vec![],
    }))
    .1
}
