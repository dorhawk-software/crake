//! A tunnel through another machine on macOS, as root on CI's Mac: craked
//! makes its own utun for the link, gives it its addresses, and routes the
//! hosts added to it there. The helper runs in this process (as it would in
//! a Linux machine on the other end), over an in-memory stream. On macOS it
//! can't keep a connection to a device (that's Linux's), so every
//! connection it's asked for fails, and the engine answers the app with a
//! refusal: an app's SYN read from the utun after its 4-byte header, the
//! reset written back with one, for IPv4 and IPv6. Without the link the
//! same connection would wait for an answer that never comes. The data
//! path to a real company network is link-e2e-test.sh's (Linux, Docker).
//! Skipped unless CRAKE_MACOS_ROOT=1.
#![cfg(target_os = "macos")]

use std::net::{SocketAddr, TcpStream};
use std::process::Command;
use std::time::{Duration, Instant};

use crake_proto::TunnelState;
use crake_proto::link::{Device, Hello, Helper, Inside, VERSION, Via, Vpn};
use craked::config::{Config, Protocol, TunnelConfig};
use craked::link::said::Said;
use craked::manager::Manager;

/// The company's hosts, as added to the tunnel.
const HOST4: &str = "203.0.113.14";
const HOST6: &str = "2001:db8::14";
/// How long the app waits for the engine's answer: it comes at once.
const ANSWER_WITHIN: Duration = Duration::from_secs(5);
/// How long the tunnel has to come up or go.
const SETTLE_WITHIN: Duration = Duration::from_secs(20);

fn enabled() -> bool {
    if std::env::var("CRAKE_MACOS_ROOT").as_deref() == Ok("1") {
        return true;
    }
    eprintln!("skipped: needs root (CRAKE_MACOS_ROOT=1)");
    false
}

fn sh(program: &str, args: &[&str]) -> String {
    let out = Command::new(program).args(args).output().unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

/// The interface `route -n get` sends `addr` out of.
fn way(addr: &str) -> String {
    let mut args = vec!["-n", "get"];
    if addr.contains(':') {
        args.push("-inet6");
    }
    args.push(addr);
    sh("route", &args)
        .lines()
        .find_map(|l| l.trim().strip_prefix("interface: ").map(str::to_owned))
        .unwrap_or_default()
}

/// What the helper says it is: a Linux helper's Hello, its VPN's device
/// named.
fn hello() -> Hello {
    Hello {
        version: VERSION,
        helper: Helper("crake-link in macos_link.rs".into()),
        via: Via::Device {
            name: Device("tun0".into()),
        },
    }
}

async fn until(mgr: &Manager, state: TunnelState, log: &std::path::Path) {
    let started = Instant::now();
    while mgr.get("globex").map(|t| t.state) != Some(state) {
        assert!(
            started.elapsed() < SETTLE_WITHIN,
            "never {state:?}: {:?}\n{}",
            mgr.get("globex"),
            std::fs::read_to_string(log).unwrap_or_default()
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// What the app hears when it connects to `host`'s port 443.
fn connect(host: &str) -> std::io::Result<TcpStream> {
    let at = SocketAddr::new(host.parse().unwrap(), 443);
    TcpStream::connect_timeout(&at, ANSWER_WITHIN)
}

/// craked with Globex, a tunnel through globex-vpn; its log's path.
async fn manager(dir: &std::path::Path) -> (std::sync::Arc<Manager>, std::path::PathBuf) {
    let log = dir.join("log");
    let cfg = Config {
        hook_socket: dir.join("hook.sock"),
        log_path: log.clone(),
        state_path: dir.join("hosts.json"),
        probing: false,
        race_first_syn: false,
        use_resolved: false,
        managed_dir: dir.join("managed.d"),
        tunnels: vec![TunnelConfig {
            display_name: Some("Globex".into()),
            ..TunnelConfig::new("globex", "container:globex-vpn", Protocol::Link)
        }],
        ..Config::default()
    };
    let mgr = Manager::new(cfg).unwrap();
    mgr.init().await.unwrap();
    (mgr, log)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tunnel_through_another_machine_on_its_own_utun() {
    if !enabled() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let (mgr, log) = manager(dir.path()).await;
    let (ours, theirs) = tokio::io::duplex(64 * 1024);
    let helper = tokio::spawn(crake_link::serve(
        theirs,
        hello(),
        up(),
        Duration::from_secs(1),
    ));
    mgr.link("globex", ours, Said::nothing()).unwrap();
    until(&mgr, TunnelState::Connected, &log).await;

    let info = mgr.get("globex").unwrap().info.unwrap();
    let dev = info.device.clone();
    assert!(dev.starts_with("utun"), "the kernel named it: {info:?}");
    let shown = sh("ifconfig", &[&dev]);
    let address = info.address.unwrap();
    let (address6, _) = info.address6.unwrap();
    assert!(shown.contains(&format!("inet {address}")), "{shown}");
    assert!(shown.contains(&format!("inet6 {address6}")), "{shown}");

    assert_ne!(way(HOST4), dev, "not added: not routed");
    mgr.add_host("globex", HOST4).await.unwrap();
    mgr.add_host("globex", HOST6).await.unwrap();
    assert_eq!(way(HOST4), dev);
    assert_eq!(way(HOST6), dev);
    let (v4, v6) = tokio::task::spawn_blocking(|| (connect(HOST4), connect(HOST6)))
        .await
        .unwrap();
    for (host, said) in [(HOST4, v4), (HOST6, v6)] {
        assert_eq!(
            said.as_ref().map_err(std::io::Error::kind).err(),
            Some(std::io::ErrorKind::ConnectionRefused),
            "{host}: {said:?}\n{}",
            std::fs::read_to_string(&log).unwrap_or_default()
        );
    }

    mgr.disconnect("globex").unwrap();
    until(&mgr, TunnelState::Off, &log).await;
    let gone = sh("ifconfig", &[&dev]);
    assert!(gone.contains("does not exist"), "its utun went: {gone}");
    mgr.shutdown().await;
    helper.abort();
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

/// Whether the log has a line saying `message`.
fn logged(log: &std::path::Path, message: &str) -> bool {
    std::fs::read_to_string(log).is_ok_and(|l| l.contains(message))
}

/// Switched on before anyone signed in inside: it waits for the VPN
/// there, connects when it's up, waits again with its hosts still
/// routed while it's down, and is back when it's up again.
#[tokio::test(flavor = "multi_thread")]
async fn a_tunnel_through_another_machine_follows_the_vpn_in_it() {
    if !enabled() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let (mgr, log) = manager(dir.path()).await;
    let (ours, theirs) = tokio::io::duplex(64 * 1024);
    let (vpn, watched) = tokio::sync::watch::channel(Vpn::Down);
    let helper = tokio::spawn(crake_link::serve(
        theirs,
        hello(),
        watched,
        Duration::from_secs(1),
    ));
    let inside = || {
        Vpn::Up(Inside {
            addresses: vec![],
            dns: vec![],
            domains: vec![],
            gateways: vec![],
        })
    };
    mgr.link("globex", ours, Said::nothing()).unwrap();
    // Its device is made, but it isn't connected while nobody signed in.
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(
        mgr.get("globex").map(|t| t.state),
        Some(TunnelState::Connecting)
    );
    vpn.send(inside()).unwrap();
    until(&mgr, TunnelState::Connected, &log).await;
    mgr.add_host("globex", HOST4).await.unwrap();
    let dev = mgr.get("globex").unwrap().info.unwrap().device;

    vpn.send(Vpn::Down).unwrap();
    until(&mgr, TunnelState::Connecting, &log).await;
    assert!(logged(&log, "The VPN in globex-vpn is down."), "{log:?}");
    assert_eq!(way(HOST4), dev, "its host stays routed while it's down");

    vpn.send(inside()).unwrap();
    until(&mgr, TunnelState::Connected, &log).await;
    assert!(
        logged(&log, "Globex is back."),
        "{:?}",
        std::fs::read_to_string(&log)
    );

    mgr.disconnect("globex").unwrap();
    until(&mgr, TunnelState::Off, &log).await;
    mgr.shutdown().await;
    helper.abort();
}
