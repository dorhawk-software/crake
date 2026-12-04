//! A tunnel that is another machine, against the real kernel, for a
//! throwaway container only. Skipped unless CRAKE_NETNS_TEST=1; run with
//! `scripts/netns-test.sh`, which also hands over the helper (CRAKE_LINK).
//!
//! The other machine is a namespace `client` whose stand-in VPN, `vpn0`, is
//! a veth into a namespace `company`, where a server answers on port 8080 at
//! 10.40.1.14 and 10.40.1.16 and nothing listens at 10.40.1.15. crake-link
//! runs in `client` (`ip netns exec`); its stdin and stdout are the link,
//! as `docker run -i` would give them. This namespace reaches the company
//! only through the link: its default route goes into a dummy device,
//! which drops everything.

#![cfg(target_os = "linux")]

#[path = "common/manager.rs"]
mod manager;
#[path = "common/script.rs"]
mod script;

use std::io::Read;
use std::net::{SocketAddr, TcpStream};
use std::process::{Command, Stdio};
use std::time::Duration;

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
fn the_machines() {
    sh("ip netns add client; ip netns add company; \
        ip link add vpn0 netns client type veth peer name corp0 netns company; \
        ip -n client link set lo up; ip -n client link set vpn0 up; \
        ip -n client addr add 10.40.255.7/16 dev vpn0; \
        ip -n company link set lo up; ip -n company link set corp0 up; \
        ip -n company addr add 10.40.1.14/16 dev corp0; \
        ip -n company addr add 10.40.1.15/16 dev corp0; \
        ip -n company addr add 10.40.1.16/16 dev corp0; \
        ip link add uplink type dummy; ip link set uplink up; \
        ip addr add 192.168.0.242/24 dev uplink; \
        ip route add default via 192.168.0.1 dev uplink");
}

/// The company's server, stopped (and waited for) when dropped, a failed
/// assertion included.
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
         import select\n\
         while True:\n\
         \x20   for r in select.select([s, t], [], [])[0]:\n\
         \x20       c, _ = r.accept(); c.sendall({ANSWER:?}.encode()); c.close()\n"
    );
    Command::new("ip")
        .args(["netns", "exec", "company", "python3", "-c", &code])
        .spawn()
        .map(Server)
        .unwrap()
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
    let at: SocketAddr = format!("{host}:8080").parse().unwrap();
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

#[tokio::test(flavor = "multi_thread")]
async fn a_tunnel_through_another_machine_reaches_what_only_it_reaches() {
    if std::env::var("CRAKE_NETNS_TEST").as_deref() != Ok("1") {
        eprintln!("skipped: set CRAKE_NETNS_TEST=1 inside a throwaway network namespace");
        return;
    }
    the_machines();
    let _server = server();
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

    // Added by hand: reached through the other machine at once.
    mgr.add_host("acme", "10.40.1.14").await.unwrap();
    mgr.add_host("acme", "10.40.1.15").await.unwrap();
    let log = || std::fs::read_to_string(dir.path().join("log")).unwrap();
    let (pinned, refusing, learned) = tokio::task::spawn_blocking(|| {
        (
            ask("10.40.1.14", Duration::from_secs(5)),
            ask("10.40.1.15", Duration::from_secs(5)),
            // Not added: no answer directly (the dummy drops it), so it's
            // tried through the link after the wait (1 s), learned, and the
            // app's own SYN sent again goes through.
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

    switched_off(&mgr, link).await;
}
