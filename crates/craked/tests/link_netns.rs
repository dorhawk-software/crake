//! A tunnel that is another machine, against the real kernel, for a
//! throwaway container only. Skipped unless CRAKE_NETNS_TEST=1; run with
//! `scripts/netns-test.sh`, which also hands over the helper (CRAKE_LINK).
//!
//! The other machine is a namespace `client` whose stand-in VPN, `vpn0`, is
//! a veth into a namespace `company`, where a server answers on port 8080 at
//! 10.40.1.14, 10.40.1.16, 10.40.1.17 and fd40::14, nothing listens at 10.40.1.15,
//! and the company's DNS at 10.40.1.53 knows `db.example.cloud`. crake-link
//! runs in `client` (`ip netns exec`); its stdin and stdout are the link,
//! as `docker run -i` would give them, and it reads the VPN's DNS where a
//! system with resolved keeps it (the container's own /run). This
//! namespace reaches the company only through the link: its default route
//! goes into a namespace `public`, whose DNS at 192.168.0.1 knows no name
//! and which drops everything else before routing it: a system that
//! doesn't forward says "unreachable" to what it can't route, which ends
//! the app's attempt before probing can take it (until 2026-12-05 a dummy
//! device dropped it all, and there was no public DNS).

#![cfg(target_os = "linux")]

#[path = "common/manager.rs"]
mod manager;
#[path = "common/script.rs"]
mod script;

use std::io::Read;
use std::net::{SocketAddr, TcpStream};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crake_proto::TunnelState;
use craked::config::{Config, Protocol, TunnelConfig};
use craked::manager::Manager;
use manager::wait_for;

/// What the company's server answers.
const ANSWER: &str = "hi from inside\n";

fn sh(cmd: &str) -> String {
    let out = Command::new("sh").arg("-c").arg(cmd).output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{cmd}: {said}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    said
}

/// The two namespaces, the veth between them and this namespace's way out.
/// `public` is that way out's router, for IPv4 and IPv6: it answers ARP
/// and neighbour discovery, then drops what it would route on, silently,
/// as a network without the company does. Until 2026-12-05 IPv6 had no
/// router: the kernel's neighbour discovery for an IPv6 host went
/// unanswered and the app's connection failed "No route to host".
fn the_machines() {
    sh("ip netns add client; ip netns add company; \
        ip link add vpn0 netns client type veth peer name corp0 netns company; \
        ip -n client link set lo up; ip -n client link set vpn0 up; \
        ip -n client addr add 10.40.255.7/16 dev vpn0; \
        ip -n company link set lo up; ip -n company link set corp0 up; \
        ip -n company addr add 10.40.1.14/16 dev corp0; \
        ip -n company addr add 10.40.1.15/16 dev corp0; \
        ip -n company addr add 10.40.1.16/16 dev corp0; \
        ip -n company addr add 10.40.1.17/16 dev corp0; \
        ip -n company addr add 10.40.1.53/16 dev corp0; \
        ip -n company addr add 10.40.1.54/16 dev corp0; \
        ip -n client addr add fd40::ff:7/48 dev vpn0 nodad; \
        ip -n company addr add fd40::14/48 dev corp0 nodad; \
        ip -n company addr add fd40::16/48 dev corp0 nodad; \
        ip -n company addr add fd40::17/48 dev corp0 nodad; \
        ip netns add public; \
        ip link add uplink type veth peer name wan0 netns public; \
        ip -n public link set lo up; ip -n public link set wan0 up; \
        ip -n public addr add 192.168.0.1/24 dev wan0; \
        ip -n public addr add fd00:1a::1/64 dev wan0 nodad; \
        ip netns exec public nft 'add table inet public; \
          add chain inet public quiet { type filter hook prerouting priority raw; policy accept; }; \
          add rule inet public quiet icmpv6 type { nd-neighbor-solicit, nd-neighbor-advert } accept; \
          add rule inet public quiet meta nfproto ipv6 drop; \
          add rule inet public quiet ip daddr != 192.168.0.1 drop'; \
        ip link set uplink up; ip addr add 192.168.0.242/24 dev uplink; \
        ip route add default via 192.168.0.1 dev uplink; \
        ip -6 addr add fd00:1a::242/64 dev uplink nodad; ip -6 route add default via fd00:1a::1 dev uplink; \
        mkdir -p /run/systemd/resolve; \
        printf 'nameserver 10.40.1.53\\nsearch acme.internal\\n' > /run/systemd/resolve/resolv.conf");
}

/// A server in a namespace, stopped (and waited for) when dropped, a
/// failed assertion included.
struct Server(std::process::Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The company's server: answers each connection and closes it.
fn server() -> Server {
    let code = format!(
        "import socket\n\
         s = socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)\n\
         s.bind(('10.40.1.14', 8080)); s.listen(8)\n\
         t = socket.socket(); t.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)\n\
         t.bind(('10.40.1.16', 8080)); t.listen(8)\n\
         u = socket.socket(); u.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)\n\
         u.bind(('10.40.1.17', 8080)); u.listen(8)\n\
         v = socket.socket(socket.AF_INET6); v.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)\n\
         v.bind(('fd40::14', 8080)); v.listen(8)\n\
         w = socket.socket(socket.AF_INET6); w.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)\n\
         w.bind(('fd40::16', 8080)); w.listen(8)\n\
         x = socket.socket(socket.AF_INET6); x.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)\n\
         x.bind(('fd40::17', 8080)); x.listen(8)\n\
         import select\n\
         while True:\n\
         \x20   for r in select.select([s, t, u, v, w, x], [], [])[0]:\n\
         \x20       c, _ = r.accept(); c.sendall({ANSWER:?}.encode()); c.close()\n"
    );
    in_namespace("company", &code)
}

fn in_namespace(namespace: &str, code: &str) -> Server {
    Command::new("ip")
        .args(["netns", "exec", namespace, "python3", "-c", code])
        .spawn()
        .map(Server)
        .unwrap()
}

/// A name a DNS server knows, and an address of it (IPv4: its A record,
/// IPv6: its AAAA).
struct Known {
    name: &'static str,
    address: &'static str,
}

/// A DNS server at `at` that knows `knows` and answers every other
/// question with NXDOMAIN.
fn dns(namespace: &str, at: &str, knows: &[Known]) -> Server {
    // (name, type) -> the record's data, as Python reads it.
    let records: Vec<String> = knows
        .iter()
        .map(|k| {
            let (kind, data) = if k.address.contains(':') {
                (
                    28,
                    format!("socket.inet_pton(socket.AF_INET6, {:?})", k.address),
                )
            } else {
                (1, format!("socket.inet_aton({:?})", k.address))
            };
            format!("({:?}, {kind}): {data}", k.name)
        })
        .collect();
    let records = records.join(", ");
    let code = format!(
        "import socket\n\
         known = {{{records}}}\n\
         s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.bind(({at:?}, 53))\n\
         while True:\n\
         \x20   q, a = s.recvfrom(512); i = 12; parts = []\n\
         \x20   while q[i]: parts.append(q[i + 1:i + 1 + q[i]].decode()); i += 1 + q[i]\n\
         \x20   end = i + 5; kind = q[i + 2]; data = known.get(('.'.join(parts), kind))\n\
         \x20   head = q[:2] + (b'\\x81\\x80\\x00\\x01\\x00\\x01' if data else b'\\x81\\x83\\x00\\x01\\x00\\x00') + b'\\x00\\x00\\x00\\x00'\n\
         \x20   rr = b'\\xc0\\x0c\\x00' + bytes([kind]) + b'\\x00\\x01\\x00\\x00\\x00\\x3c\\x00' + bytes([len(data)]) + data if data else b''\n\
         \x20   s.sendto(head + q[12:end] + rr, a)\n"
    );
    in_namespace(namespace, &code)
}

/// What an app asking public DNS for `name`'s records of `kind` (1: A,
/// 28: AAAA) hears: the addresses, or none.
fn look_up(name: &str, kind: u8) -> Vec<std::net::IpAddr> {
    let mut question = vec![0x4c, 0x6b, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for part in name.split('.') {
        question.push(u8::try_from(part.len()).unwrap());
        question.extend_from_slice(part.as_bytes());
    }
    question.extend_from_slice(&[0, 0, kind, 0, 1]);
    let app = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
    app.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    app.send_to(&question, "192.168.0.1:53").unwrap();
    let mut answer = [0u8; 1500];
    let (n, _) = app.recv_from(&mut answer).expect("public DNS answered");
    craked::dns::parse_message(&answer[..n])
        .map(|a| a.addrs)
        .unwrap_or_default()
}

fn config(dir: &std::path::Path) -> Config {
    Config {
        probing: true,
        probe_wait_secs: 1,
        apply_network: true,
        tunnels: vec![TunnelConfig {
            display_name: Some("ACME".into()),
            ..TunnelConfig::new("acme", "container:acme-vpn", Protocol::Link)
        }],
        ..manager::setup(dir, "exit 1")
    }
}

/// What the server says to a connection from here, or why there was none.
fn ask(host: &str, within: Duration) -> std::io::Result<String> {
    let at = SocketAddr::new(host.parse().unwrap(), 8080);
    let mut conn = TcpStream::connect_timeout(&at, within)?;
    conn.set_read_timeout(Some(within))?;
    let mut said = String::new();
    conn.read_to_string(&mut said)?;
    Ok(said)
}

/// crake-link on the other machine, as the app would start it; its stdio
/// as one stream.
fn helper_in_client() -> (
    tokio::process::Child,
    tokio::io::Join<tokio::process::ChildStdout, tokio::process::ChildStdin>,
) {
    let helper = std::env::var("CRAKE_LINK").expect("scripts/netns-test.sh names the helper");
    let mut link = tokio::process::Command::new("ip")
        .args(["netns", "exec", "client", &helper, "--device", "vpn0"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let io = tokio::io::join(link.stdout.take().unwrap(), link.stdin.take().unwrap());
    (link, io)
}

/// Switched off: the device goes, and the helper with the link.
async fn switched_off(mgr: &Manager, mut link: tokio::process::Child) {
    mgr.disconnect("acme").unwrap();
    wait_for(mgr, "acme", TunnelState::Off).await;
    let gone = Command::new("ip")
        .args(["link", "show", "crake-acme"])
        .output()
        .unwrap();
    assert!(!gone.status.success(), "crake-acme is still there");
    let ended = tokio::time::timeout(Duration::from_secs(5), link.wait()).await;
    assert!(ended.is_ok(), "the helper outlived its link");
}

/// Hosts added by hand reached (or refused, as the company refuses them)
/// through the other machine at once; one not added learned by probing.
async fn hosts_added_refused_and_learned(mgr: &Manager, log: &dyn Fn() -> String) {
    mgr.add_host("acme", "10.40.1.14").await.unwrap();
    mgr.add_host("acme", "10.40.1.15").await.unwrap();
    let (pinned, refusing, learned) = tokio::task::spawn_blocking(|| {
        (
            ask("10.40.1.14", Duration::from_secs(5)),
            ask("10.40.1.15", Duration::from_secs(5)),
            // Not added: no answer directly (`public` passes nothing on),
            // so it's tried through the link after the wait (1 s), learned,
            // and the app's own SYN sent again goes through.
            ask("10.40.1.16", Duration::from_secs(12)),
        )
    })
    .await
    .unwrap();
    assert_eq!(
        pinned.as_deref().ok(),
        Some(ANSWER),
        "{pinned:?}\n{}",
        log()
    );
    // What the company's network said, said to the app: refused, at once.
    assert_eq!(
        refusing.as_ref().map_err(std::io::Error::kind).err(),
        Some(std::io::ErrorKind::ConnectionRefused),
        "{refusing:?}"
    );
    assert_eq!(
        learned.as_deref().ok(),
        Some(ANSWER),
        "{learned:?}\n{}",
        log()
    );
    let set = sh("nft list set inet crake learned_acme");
    assert!(set.contains("10.40.1.16"), "{set}");
}

/// An IPv6 host added by hand: reached through the other machine, as an
/// IPv4 one is (the link's device has an address of each).
async fn an_ipv6_host_added_is_reached(mgr: &Manager, log: &dyn Fn() -> String) {
    mgr.add_host("acme", "fd40::14").await.unwrap();
    let reached = tokio::task::spawn_blocking(|| ask("fd40::14", Duration::from_secs(5)))
        .await
        .unwrap();
    assert_eq!(
        reached.as_deref().ok(),
        Some(ANSWER),
        "{reached:?}\n{}",
        log()
    );
}

/// An IPv6 host not added: no answer directly (`public` drops IPv6), so
/// it's tried through the link after the wait, learned into the tunnel's
/// IPv6 set, and the app's own SYN sent again goes through.
async fn an_ipv6_host_not_added_is_learned(log: &dyn Fn() -> String) {
    let learned = tokio::task::spawn_blocking(|| ask("fd40::16", Duration::from_secs(12)))
        .await
        .unwrap();
    assert_eq!(
        learned.as_deref().ok(),
        Some(ANSWER),
        "{learned:?}\n{}",
        log()
    );
    let set = sh("nft list set inet crake learned6_acme");
    assert!(set.contains("fd40::16"), "{set}");
}

/// A name's IPv6 address only the company's DNS knows: public DNS says
/// there's no such name, the company's is asked through the link, and the
/// address is routed before the app's first packet.
async fn a_name_s_ipv6_address_only_its_dns_knows_is_routed_first(log: &dyn Fn() -> String) {
    let (found, reached) = tokio::task::spawn_blocking(|| {
        let found = look_up("db.example.cloud", 28);
        let routed = sh("nft list set inet crake learned6_acme");
        assert!(routed.contains("fd40::17"), "not routed first: {routed}");
        (found, ask("fd40::17", Duration::from_millis(500)))
    })
    .await
    .unwrap();
    let db: std::net::IpAddr = "fd40::17".parse().unwrap();
    assert_eq!(found, vec![db], "{}", log());
    assert_eq!(
        reached.as_deref().ok(),
        Some(ANSWER),
        "{reached:?}\n{}",
        log()
    );
}

/// A name only the company's DNS knows: public DNS says there's no such
/// name, the company's DNS is asked through the link, and its address is
/// routed before the app's first packet, so that reaches it at once.
async fn a_name_only_its_dns_knows_is_routed_first(log: &dyn Fn() -> String) {
    let (found, reached) = tokio::task::spawn_blocking(|| {
        let found = look_up("db.example.cloud", 1);
        let routed = sh("nft list set inet crake learned_acme");
        assert!(routed.contains("10.40.1.17"), "not routed first: {routed}");
        (found, ask("10.40.1.17", Duration::from_millis(500)))
    })
    .await
    .unwrap();
    let db: std::net::IpAddr = "10.40.1.17".parse().unwrap();
    assert_eq!(found, vec![db], "{}", log());
    assert_eq!(
        reached.as_deref().ok(),
        Some(ANSWER),
        "{reached:?}\n{}",
        log()
    );
}

/// The VPN changes while up, as a client's reconnect can leave it: its
/// DNS moves to another server and a second gateway appears (a host
/// route through a router). Both are followed without the VPN going
/// down: a name only the new server knows is routed first, and a network
/// that covers the new gateway isn't sent through the link.
async fn a_change_while_up_is_followed(mgr: &Manager, log: &dyn Fn() -> String) {
    // The new gateway's route leaves by the machine's own network (a
    // dummy here), as a client's route to its server does: one on the
    // VPN's own device isn't a gateway.
    sh(
        "ip -n client link add eth0 type dummy; ip -n client link set eth0 up; \
        ip -n client addr add 192.0.2.7/24 dev eth0; \
        ip -n client route add 203.0.113.9/32 via 192.0.2.1 dev eth0; \
        printf 'nameserver 10.40.1.54\\nsearch acme.internal\\n' > /run/systemd/resolve/resolv.conf",
    );
    let moved: std::net::IpAddr = "10.40.1.54".parse().unwrap();
    let followed = Instant::now() + Duration::from_secs(5);
    while !mgr
        .get("acme")
        .and_then(|t| t.info)
        .is_some_and(|i| i.servers == [moved])
    {
        assert!(
            Instant::now() < followed,
            "the new DNS wasn't followed\n{}",
            log()
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let (found, routed) = tokio::task::spawn_blocking(|| {
        (
            look_up("files.example.cloud", 1),
            sh("nft list set inet crake learned_acme"),
        )
    })
    .await
    .unwrap();
    let files: std::net::IpAddr = "10.40.1.15".parse().unwrap();
    assert_eq!(found, vec![files], "asked of the new DNS\n{}", log());
    assert!(routed.contains("10.40.1.15"), "not routed first: {routed}");
    let refused = mgr.pin("acme", "203.0.113.0/24").await.unwrap_err();
    assert!(
        refused.to_string().contains("would cut the tunnel off"),
        "{refused}"
    );
    assert_eq!(
        mgr.get("acme").map(|t| t.state),
        Some(TunnelState::Connected)
    );
    assert!(
        !log().contains("ACME is back."),
        "nothing went down\n{}",
        log()
    );
}

/// The app hears the client's container stop (Docker's `die`) and says so
/// (`machine_stopped`, twice here, as a stop and a restart's first half
/// both end in `die`): the log says "acme-vpn stopped." once, and its VPN
/// going down with it (the device's address gone, as with the client's
/// process) isn't said again. Back, it's back.
async fn a_stopped_machine_is_said_once(mgr: &Manager, log: &dyn Fn() -> String) {
    mgr.machine_stopped("acme").unwrap();
    mgr.machine_stopped("acme").unwrap();
    sh("ip -n client addr flush dev vpn0");
    wait_for(mgr, "acme", TunnelState::Connecting).await;
    let said = log();
    assert_eq!(said.matches("acme-vpn stopped.").count(), 1, "{said}");
    assert!(!said.contains("The VPN in acme-vpn is down."), "{said}");
    sh("ip -n client addr add 10.40.255.7/16 dev vpn0; \
        ip -n client addr add fd40::ff:7/48 dev vpn0 nodad");
    wait_for(mgr, "acme", TunnelState::Connected).await;
    assert!(log().contains("ACME is back."), "{}", log());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tunnel_through_another_machine_reaches_what_only_it_reaches() {
    if std::env::var("CRAKE_NETNS_TEST").as_deref() != Ok("1") {
        eprintln!("skipped: set CRAKE_NETNS_TEST=1 inside a throwaway network namespace");
        return;
    }
    the_machines();
    let _server = server();
    let _public_dns = dns("public", "192.168.0.1", &[]);
    let _company_dns = dns(
        "company",
        "10.40.1.53",
        &[
            Known {
                name: "db.example.cloud",
                address: "10.40.1.17",
            },
            Known {
                name: "db.example.cloud",
                address: "fd40::17",
            },
        ],
    );
    let _moved_dns = dns(
        "company",
        "10.40.1.54",
        &[Known {
            name: "files.example.cloud",
            address: "10.40.1.15",
        }],
    );
    let dir = tempfile::tempdir().unwrap();
    let mgr = Manager::new(config(dir.path())).unwrap();
    mgr.init().await.unwrap();

    // Not before the app hands craked the helper.
    let refused = mgr.connect("acme").unwrap_err().to_string();
    assert!(refused.contains("from the app"), "{refused}");

    let (link, io) = helper_in_client();
    mgr.link("acme", io, craked::link::said::Said::nothing())
        .unwrap();
    wait_for(&mgr, "acme", TunnelState::Connected).await;
    let device = sh("ip -br addr show crake-acme");
    assert!(device.contains("198.18.0.1/32"), "{device}");

    let log = || std::fs::read_to_string(dir.path().join("log")).unwrap();
    hosts_added_refused_and_learned(&mgr, &log).await;
    a_name_only_its_dns_knows_is_routed_first(&log).await;
    an_ipv6_host_added_is_reached(&mgr, &log).await;
    an_ipv6_host_not_added_is_learned(&log).await;
    a_name_s_ipv6_address_only_its_dns_knows_is_routed_first(&log).await;
    a_change_while_up_is_followed(&mgr, &log).await;
    a_stopped_machine_is_said_once(&mgr, &log).await;

    switched_off(&mgr, link).await;
}
