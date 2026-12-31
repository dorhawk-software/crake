//! Windows and macOS: craked's own DNS server, where the system sends the
//! tunnels' domains (`resolved`: NRPT rules, /etc/resolver files). Linux
//! holds the tunnel DNS's answers in NFQUEUE until their addresses are
//! routed; here craked asks the tunnel's DNS
//! itself, through the tunnel, routes the answer's addresses, and only then
//! replies: routed before the first packet. Names of craked's own links
//! are answered here too: refused (`crake-hush`, kept private) or from
//! memory (`crake-keep`, a tunnel whose DNS stopped answering). Over UDP
//! and TCP (the system asks again over TCP when an answer was truncated);
//! a question that came over TCP is asked of the tunnel's DNS over TCP.
//! Short names (`manager::short_names`) come here as the system asks
//! them: with no domain after them (macOS), or under the suffix
//! `dns::SHORT_SUFFIX` or one of the system's own (Windows,
//! `dns::SYSTEM_SUFFIXES`).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddrV4};
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpSocket, TcpStream, UdpSocket};

use crate::added::Name;
use crate::dns_ask::Said;
use crate::manager::Manager;

/// How long a tunnel's DNS gets to answer.
const WAIT: Duration = Duration::from_secs(3);

/// How soon a held question is asked again when its asking failed at once
/// (no socket, no route yet) rather than after WAIT.
const AGAIN: Duration = Duration::from_millis(250);

/// How long a name kept private for a tunnel that is connecting waits for
/// it to come up: Windows' DNS client gives up on a question after about
/// ten seconds anyway.
const UNTIL_UP: Duration = Duration::from_secs(10);

/// How long a TCP client may stay quiet between questions.
const IDLE: Duration = Duration::from_secs(10);

/// Serve on `addr`, UDP and TCP, for the daemon's lifetime.
pub fn spawn(mgr: Arc<Manager>, addr: SocketAddrV4) -> Result<()> {
    afresh();
    let std_sock = std::net::UdpSocket::bind(addr)?;
    std_sock.set_nonblocking(true)?;
    let sock = Arc::new(UdpSocket::from_std(std_sock)?);
    let std_listener = std::net::TcpListener::bind(addr)?;
    std_listener.set_nonblocking(true)?;
    let listener = TcpListener::from_std(std_listener)?;
    let tcp_mgr = Arc::clone(&mgr);
    tokio::spawn(async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                continue;
            };
            tokio::spawn(serve_tcp(Arc::clone(&tcp_mgr), stream));
        }
    });
    tokio::spawn(async move {
        let mut buf = vec![0u8; crate::dns::BUFFER];
        loop {
            let Ok((n, from)) = sock.recv_from(&mut buf).await else {
                continue;
            };
            let query = buf[..n].to_vec();
            let (mgr, sock) = (Arc::clone(&mgr), Arc::clone(&sock));
            tokio::spawn(async move {
                if let Some(reply) = answer(&mgr, &query, false).await {
                    let _ = sock.send_to(&reply, from).await;
                }
            });
        }
    });
    Ok(())
}

/// Nothing is known of the system's DNS yet, whatever an earlier craked in
/// this process found: its wait to stand in again (`RETRY`) ended with it
/// (the scenarios' Mac, 2026-12-31: no name was rescued after the one
/// with a silent DNS).
fn afresh() {
    *watch() = crate::stand_in::Watch::afresh();
    super::dns_links::set_given_back(false);
}

/// One TCP client's questions, each with its two-byte length, until it
/// goes quiet or away.
async fn serve_tcp(mgr: Arc<Manager>, mut stream: TcpStream) {
    while let Ok(Some(query)) = tokio::time::timeout(IDLE, read_message(&mut stream)).await {
        let Some(reply) = answer(&mgr, &query, true).await else {
            return;
        };
        if write_message(&mut stream, &reply).await.is_err() {
            return;
        }
    }
}

/// One DNS message over TCP (RFC 1035 4.2.2: its length first).
async fn read_message(stream: &mut TcpStream) -> Option<Vec<u8>> {
    let len = stream.read_u16().await.ok()?;
    let mut msg = vec![0u8; usize::from(len)];
    stream.read_exact(&mut msg).await.ok()?;
    Some(msg)
}

async fn write_message(stream: &mut TcpStream, msg: &[u8]) -> std::io::Result<()> {
    let len = u16::try_from(msg.len()).map_err(std::io::Error::other)?;
    let mut out = Vec::with_capacity(msg.len() + 2);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(msg);
    stream.write_all(&out).await
}

/// The reply to one query; `tcp`: it came over TCP, so the whole answer
/// is wanted, not one cut to a datagram.
async fn answer(mgr: &Arc<Manager>, query: &[u8], tcp: bool) -> Option<Vec<u8>> {
    let (name, _) = crate::keep::question(query)?;
    // Windows completes a short name with the system's own suffixes too.
    #[cfg(windows)]
    super::windows::refresh_system_suffixes();
    // A short name you chose a tunnel's full name for.
    if let Some(reply) = mgr.short_name_answer(query).await {
        return Some(reply);
    }
    // Windows asks one as git.crake.internal (its adapter's suffix).
    if name.ends_with(&format!(".{}", crate::dns::SHORT_SUFFIX)) {
        return mgr.answer_short(query).await;
    }
    until_up(mgr, &name).await;
    let Some((device, servers)) = super::dns_links::owner(&name) else {
        if super::dns_links::public() || super::dns_links::listed(&name) {
            return public(mgr, &name, query, tcp).await;
        }
        // Not a name of any link now: say so at once.
        return crate::hush::refuse(query);
    };
    match device.as_str() {
        crate::hush::DEVICE => crate::hush::refuse(query),
        crate::keep::DEVICE => mgr.keep_answer(query).await,
        // One you left out of what goes through it: its DNS may give an
        // address only the tunnel reaches.
        _ if mgr.goes_around(&device, &name) => public(mgr, &name, query, tcp).await,
        _ => through(mgr, (&device, &servers), query, tcp).await,
    }
}

/// A tunnel's name: asked of its DNS servers through its device.
async fn through(
    mgr: &Arc<Manager>,
    (device, servers): (&str, &[IpAddr]),
    // practices-allow types: a DNS message as it came
    query: &[u8],
    tcp: bool,
    // practices-allow types: a DNS message as it goes out
) -> Option<Vec<u8>> {
    // A tunnel that just came up may pass nothing yet: asked again until
    // it answers (`Manager::dns_held_until`).
    let held_until = mgr
        .dns_held_until(device)
        .map(tokio::time::Instant::from_std);
    let reply = held(held_until, || async {
        if tcp {
            ask_tcp(query, Some(device), servers).await
        } else {
            ask(query, Some(device), servers).await
        }
    })
    .await;
    let Some(reply) = reply else {
        return crate::hush::reply_code(query, SERVFAIL);
    };
    mgr.tunnel_reply(device, query, reply).await
}

/// `ask_once` until it answers, while `until` hasn't passed; with no
/// `until`, once.
async fn held<F, A, R>(until: Option<tokio::time::Instant>, mut ask_once: F) -> Option<R>
where
    F: FnMut() -> A,
    A: std::future::Future<Output = Option<R>>,
{
    loop {
        let started = tokio::time::Instant::now();
        let reply = ask_once().await;
        if reply.is_some() || until.is_none_or(|until| tokio::time::Instant::now() >= until) {
            return reply;
        }
        if started.elapsed() < AGAIN {
            tokio::time::sleep(AGAIN).await;
        }
    }
}

/// A name kept private for a tunnel that is signing in waits for it to
/// be up (UNTIL_UP at most), then is asked of its DNS like any other.
async fn until_up(mgr: &Manager, name: &str) {
    let until = tokio::time::Instant::now() + UNTIL_UP;
    waited(until, || {
        // practices-allow types: dns_links names its links by device, craked's own among them
        super::dns_links::owner(name).is_some_and(|(d, _)| d == crate::hush::DEVICE)
            && mgr.connecting_for(name)
    })
    .await;
}

/// Waits while `still` holds, until `until` at most.
async fn waited(until: tokio::time::Instant, mut still: impl FnMut() -> bool) {
    while still() && tokio::time::Instant::now() < until {
        tokio::time::sleep(AGAIN).await;
    }
}

/// A public name: asked of the system's own DNS servers, whose answer the
/// manager may rescue (a name only a tunnel knows, a public name with a
/// private address).
async fn public(
    mgr: &Arc<Manager>,
    name: &str,
    // practices-allow types: a DNS message as it came
    query: &[u8],
    tcp: bool,
    // practices-allow types: a DNS message as it goes out
) -> Option<Vec<u8>> {
    let name = Name::new(name);
    // They don't answer craked now: what you listed doesn't wait for them.
    if let Some(name) = name.as_ref().filter(|_| super::dns_links::given_back())
        && let Some(reply) = mgr.listed_answer(name, query).await
    {
        return Some(reply);
    }
    let servers = super::system_dns();
    let reply = if tcp {
        ask_tcp(query, None, &servers).await
    } else {
        ask(query, None, &servers).await
    };
    let Some(reply) = reply else {
        return match name {
            Some(name) => unanswered(mgr, name, query).await,
            // Not a host's name: nobody's list has it.
            None => crate::hush::reply_code(query, SERVFAIL),
        };
    };
    watch().answered();
    mgr.offer_short_name(&reply);
    Some(mgr.rescue_answer(&reply).await.unwrap_or(reply))
}

/// The system's servers left `name` unanswered: a tunnel's DNS may know
/// one you listed. Counted either way (`stand_in::Watch`).
async fn unanswered(
    mgr: &Arc<Manager>,
    name: Name,
    // practices-allow types: a DNS message as it came
    query: &[u8],
    // practices-allow types: a DNS message as it goes out
) -> Option<Vec<u8>> {
    let reply = mgr.listed_answer(&name, query).await;
    if watch().unanswered(name) {
        tokio::spawn(ask_the_system_s_dns(Arc::clone(mgr)));
    }
    reply.or_else(|| crate::hush::reply_code(query, SERVFAIL))
}

/// Several names went unanswered: the system's servers are asked for the
/// root's, which any that works knows. Silent there too, the system gets
/// its DNS back.
async fn ask_the_system_s_dns(mgr: Arc<Manager>) {
    let servers = super::system_dns();
    let root = crate::dns::query(ROOT_ID, "", hickory_proto::rr::RecordType::NS);
    if ask(&root, None, &servers).await.is_some() {
        watch().answered();
        return;
    }
    if watch().silent() {
        tracing::warn!("the system's DNS servers {servers:?} don't answer Crake");
        give_the_system_its_dns_back(&mgr);
    }
}

/// The id of the question for the root's servers, on a socket of its own.
const ROOT_ID: u16 = 0x4352;

/// SERVFAIL: no answer to give.
const SERVFAIL: u8 = 2;

/// Whether the system's servers answer craked's public questions.
static WATCH: std::sync::Mutex<crate::stand_in::Watch> =
    std::sync::Mutex::new(crate::stand_in::Watch::afresh());

fn watch() -> std::sync::MutexGuard<'static, crate::stand_in::Watch> {
    WATCH
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The system's servers stopped answering craked: rather than fail every
/// name, public names go straight to them again (a full tunnel's still
/// go through it), and craked stands in again `RETRY` later.
fn give_the_system_its_dns_back(mgr: &Arc<Manager>) {
    super::dns_links::set_given_back(true);
    if let Err(e) = super::resolved::refresh_public() {
        tracing::warn!("giving the system its DNS back: {e:#}");
    }
    let minutes = crate::stand_in::RETRY.as_secs() / crate::units::SECS_PER_MINUTE;
    mgr.log().system(
        None,
        "This network's DNS doesn't answer through Crake.",
        Some(format!(
            "The computer asks it directly again, so the internet keeps working. Names you listed or added still go through their tunnels. Others only a tunnel knows may not resolve meanwhile; Crake tries again in {minutes} minutes."
        )),
    );
    tokio::spawn(async {
        tokio::time::sleep(crate::stand_in::RETRY).await;
        watch().retry();
        super::dns_links::set_given_back(false);
        if let Err(e) = super::resolved::refresh_public() {
            tracing::warn!("standing in for the system's DNS again: {e:#}");
        }
    });
}

/// Which of the servers asked answered last: asked first next time.
static ORDER: crate::dns_ask::Order = crate::dns_ask::Order::new();

/// Ask DNS servers (IPv4 or IPv6), the one that answered last first and
/// the next when it's quiet (`dns_ask`): a tunnel's through the tunnel
/// (`device`).
async fn ask(query: &[u8], device: Option<&str>, servers: &[IpAddr]) -> Option<Vec<u8>> {
    let (query, device) = (Arc::<[u8]>::from(query), device.map(str::to_owned));
    crate::dns_ask::first_answer(&ORDER, servers, crate::dns_ask::NEXT_AFTER, |server| {
        let question = ask_one(Arc::clone(&query), device.clone(), server);
        async { said(question.await) }
    })
    .await
}

/// A server's reply, if it came: an answer, or a refusal another server
/// may know better than.
// practices-allow types: a DNS message, as it came off the wire
fn said(reply: Option<Vec<u8>>) -> Said<Vec<u8>> {
    match reply {
        None => Said::Nothing,
        Some(reply) if crate::dns::refuses(&reply) => Said::Refused(reply),
        Some(reply) => Said::Answer(reply),
    }
}

async fn ask_one(query: Arc<[u8]>, device: Option<String>, server: IpAddr) -> Option<Vec<u8>> {
    let any: IpAddr = if server.is_ipv6() {
        Ipv6Addr::UNSPECIFIED.into()
    } else {
        Ipv4Addr::UNSPECIFIED.into()
    };
    let sock = UdpSocket::bind((any, 0)).await.ok()?;
    if let Some(device) = &device {
        super::bind_device(&sock, device).ok()?;
    }
    let to = super::dns_socket(server, crate::dns::PORT);
    sock.send_to(&query, to).await.ok()?;
    let mut buf = vec![0u8; crate::dns::BUFFER];
    let n = tokio::time::timeout(WAIT, sock.recv(&mut buf))
        .await
        .ok()?
        .ok()?;
    buf.truncate(n);
    Some(buf)
}

/// The same over TCP.
async fn ask_tcp(query: &[u8], device: Option<&str>, servers: &[IpAddr]) -> Option<Vec<u8>> {
    let (query, device) = (Arc::<[u8]>::from(query), device.map(str::to_owned));
    crate::dns_ask::first_answer(&ORDER, servers, crate::dns_ask::NEXT_AFTER, |server| {
        let question = ask_one_tcp(Arc::clone(&query), device.clone(), server);
        async { said(question.await) }
    })
    .await
}

async fn ask_one_tcp(query: Arc<[u8]>, device: Option<String>, server: IpAddr) -> Option<Vec<u8>> {
    let sock = if server.is_ipv6() {
        TcpSocket::new_v6()
    } else {
        TcpSocket::new_v4()
    }
    .ok()?;
    if let Some(device) = &device {
        super::bind_device(&sock, device).ok()?;
    }
    let exchange = async {
        let mut stream = sock
            .connect(super::dns_socket(server, crate::dns::PORT))
            .await
            .ok()?;
        write_message(&mut stream, &query).await.ok()?;
        read_message(&mut stream).await
    };
    tokio::time::timeout(WAIT, exchange).await.ok()?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// A stand-in for a tunnel's DNS: silent its first `silent_times`
    /// (each after WAIT, as a real one), then an answer.
    #[derive(Default)]
    struct StandIn {
        silent_times: u32,
        asked: AtomicU32,
    }

    impl StandIn {
        async fn ask(&self) -> Option<&'static str> {
            if self.asked.fetch_add(1, Ordering::SeqCst) < self.silent_times {
                tokio::time::sleep(WAIT).await;
                return None;
            }
            Some("answer")
        }

        fn asked(&self) -> u32 {
            self.asked.load(Ordering::SeqCst)
        }
    }

    #[test]
    fn a_craked_that_starts_stands_in_for_the_systems_dns() {
        crate::sys::dns_links::set_given_back(true);
        afresh();
        assert!(!crate::sys::dns_links::given_back());
    }

    /// Initech's gateway passed nothing for about 12 s after a browser
    /// sign-in (2026-12-07): a page opened at once said "can't be found",
    /// as craked failed the question after one WAIT. Held, it's answered.
    #[tokio::test(start_paused = true)]
    async fn a_tunnel_just_up_is_asked_until_it_answers() {
        let dns = StandIn {
            silent_times: 4,
            ..StandIn::default()
        };
        let until = tokio::time::Instant::now() + Duration::from_secs(30);
        assert_eq!(held(Some(until), || dns.ask()).await, Some("answer"));
        assert_eq!(dns.asked(), 5);
    }

    #[tokio::test(start_paused = true)]
    async fn any_other_tunnel_is_asked_once() {
        let dns = StandIn {
            silent_times: 4,
            ..StandIn::default()
        };
        assert_eq!(held(None, || dns.ask()).await, None);
        assert_eq!(dns.asked(), 1);
    }

    /// A page opened as the browser said "signed in" came seconds before
    /// the tunnel was up (2026-12-07, 0.22.1 in the Windows VM): its name,
    /// kept private, was refused, and Edge said it couldn't reach it.
    #[tokio::test(start_paused = true)]
    async fn a_name_waits_while_its_tunnel_is_connecting() {
        let start = tokio::time::Instant::now();
        let mut checks = 0;
        waited(start + Duration::from_secs(10), || {
            checks += 1;
            checks <= 7
        })
        .await;
        assert_eq!(checks, 8);
        assert_eq!(start.elapsed(), AGAIN * 7);
    }

    #[tokio::test(start_paused = true)]
    async fn a_name_waits_no_longer_than_its_limit() {
        let start = tokio::time::Instant::now();
        waited(start + Duration::from_secs(10), || true).await;
        assert!(start.elapsed() >= Duration::from_secs(10));
        assert!(start.elapsed() < Duration::from_secs(10) + AGAIN * 2);
    }

    #[tokio::test(start_paused = true)]
    async fn a_hold_ends_when_its_time_is_up() {
        let dns = StandIn {
            silent_times: u32::MAX,
            ..StandIn::default()
        };
        let start = tokio::time::Instant::now();
        let until = start + Duration::from_secs(10);
        assert_eq!(held(Some(until), || dns.ask()).await, None);
        // Asked at 0, 3, 6 and 9 s; the last ended at 12 s, past the hold.
        assert_eq!(dns.asked(), 4);
        assert!(start.elapsed() < Duration::from_secs(10) + WAIT);
    }
}
