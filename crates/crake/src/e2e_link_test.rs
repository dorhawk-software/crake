//! A tunnel through another machine with real Docker
//! (`scripts/link-e2e-test.sh`; skipped unless it names the helper and the
//! client). This test plays the app with the app's own code: it makes the
//! helper's image from the static helper, starts the helper beside the
//! client's container and hands craked its ends over real D-Bus. The
//! client stands in for a VPN client: its eth0 is on a network of its own
//! where the company's servers answer (10.40.1.14 and 10.40.1.16, port
//! 8080), which this container (no network) reaches only through the link.

use std::io::Read;
use std::net::{SocketAddr, TcpStream};
use std::process::Command as Process;
use std::sync::Arc;
use std::time::{Duration, Instant};

use craked::config::{Config, Protocol, TunnelConfig};
use craked::manager::Manager;

use crate::client::Command;
use crate::link::start::{Started, launch, stop};
use crate::test_app::App;

/// What the company's servers answer.
const ANSWER: &str = "hi from inside\n";
/// The tunnel.
const ACME: &str = "acme";

/// A shell command that must work.
fn sh(cmd: &str) {
    let done = Process::new("sh").arg("-c").arg(cmd).output().unwrap();
    assert!(
        done.status.success(),
        "{cmd}: {}",
        String::from_utf8_lossy(&done.stderr)
    );
}

/// docker, as the person would run it; whether it worked.
fn docker(args: &[&str]) -> bool {
    Process::new("docker")
        .args(args)
        .status()
        .is_ok_and(|s| s.success())
}

fn config(dir: &std::path::Path, client: &str) -> Config {
    Config {
        hook_path: "/bin/true".into(),
        hook_socket: dir.join("hook.sock"),
        openconnect: "/bin/false".into(),
        openvpn: "openvpn".into(),
        charon: "charon".into(),
        charon_unit: None,
        log_path: dir.join("log"),
        state_path: dir.join("hosts.json"),
        learned_expiry_days: 7,
        probing: true,
        race_first_syn: false,
        probe_wait_secs: 1,
        dns_check_secs: craked::config::DNS_CHECK_SECS,
        never: vec![],
        use_resolved: false,
        apply_network: true,
        managed_dir: dir.join("managed.d"),
        tunnels: vec![TunnelConfig {
            display_name: Some("ACME".into()),
            ..TunnelConfig::new(ACME, &format!("container:{client}/eth0"), Protocol::Link)
        }],
    }
}

/// What a company server says to a connection from here, or why nothing.
fn ask(host: &str, within: Duration) -> std::io::Result<String> {
    let at: SocketAddr = format!("{host}:8080").parse().unwrap();
    let mut conn = TcpStream::connect_timeout(&at, within)?;
    conn.set_read_timeout(Some(within))?;
    let mut said = String::new();
    conn.read_to_string(&mut said)?;
    Ok(said)
}

/// `host` answers from inside within `wait`, asked again until then.
async fn answers(host: &'static str, wait: Duration) -> std::io::Result<String> {
    tokio::task::spawn_blocking(move || {
        let end = Instant::now() + wait;
        loop {
            let said = ask(host, Duration::from_secs(2));
            if said.as_deref().ok() == Some(ANSWER) || Instant::now() > end {
                return said;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    })
    .await
    .unwrap()
}

/// Switched on as the app does it: the helper started beside the client,
/// craked given its ends; connected.
async fn switched_on(
    app: &mut App,
    requests: &async_channel::Sender<crate::Request>,
) -> (std::process::Child, std::process::Child) {
    let tunnel = app
        .model
        .tunnels
        .iter()
        .find(|t| t.name == ACME)
        .cloned()
        .unwrap();
    let Started {
        docker,
        events,
        ends,
    } = launch(&tunnel, requests.clone()).unwrap();
    app.send(Command::OpenLink(ACME.into(), Arc::new(ends)));
    app.within(Duration::from_secs(20), "ACME connected", |m| {
        m.tunnels
            .iter()
            .any(|t| t.name == ACME && t.state == "connected")
    })
    .await;
    (docker, events)
}

/// Switched off as the app does it: craked lets go, the helper ends.
async fn switched_off(app: &mut App, docker: std::process::Child, events: std::process::Child) {
    app.send(Command::Disconnect(ACME.into()));
    app.within(Duration::from_secs(10), "ACME off", |m| {
        m.tunnels.iter().any(|t| t.name == ACME && t.state == "off")
    })
    .await;
    tokio::task::spawn_blocking(move || stop(docker, events))
        .await
        .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tunnel_through_a_container_reaches_what_only_it_reaches() {
    let (Ok(helper), Ok(client)) = (
        std::env::var("CRAKE_LINK_HELPER"),
        std::env::var("CRAKE_LINK_CLIENT"),
    ) else {
        eprintln!("skipped: scripts/link-e2e-test.sh runs it");
        return;
    };
    // Direct goes nowhere: a default route into a device that drops all.
    sh(
        "ip link set lo up; ip link add uplink type dummy; ip link set uplink up; \
        ip addr add 192.168.0.242/24 dev uplink; ip route add default via 192.168.0.1 dev uplink",
    );

    // The image, made from the static helper as the first switch-on does.
    let image = crate::link::image();
    docker(&["rmi", "-f", &image]);
    crate::link::image::ensure_from(Some(helper.into())).unwrap();
    assert!(
        docker(&["image", "inspect", "--format", "{{.Id}}", &image]),
        "{image} wasn't made"
    );

    let dir = tempfile::tempdir().unwrap();
    let mgr = Manager::new(config(dir.path(), &client)).unwrap();
    mgr.init().await.unwrap();
    let mut app = crate::test_app::serve(mgr, dir.path());
    app.until("ACME", |m| m.tunnels.iter().any(|t| t.name == ACME))
        .await;
    let (requests, asked) = async_channel::unbounded();
    let (helper, events) = switched_on(&mut app, &requests).await;

    // Added by hand: reached through the client at once.
    app.send(Command::AddHosts(ACME.into(), vec!["10.40.1.14".into()]));
    let pinned = answers("10.40.1.14", Duration::from_secs(5)).await;
    assert_eq!(pinned.as_deref().ok(), Some(ANSWER), "{pinned:?}");
    // Not added: no answer directly, so it's tried through the link after
    // the wait (1 s) and learned.
    let learned = answers("10.40.1.16", Duration::from_secs(15)).await;
    assert_eq!(learned.as_deref().ok(), Some(ANSWER), "{learned:?}");

    // The client restarts: the app hears it and switches ACME off and on.
    assert!(docker(&["restart", "--time", "1", &client]));
    let heard = tokio::time::timeout(Duration::from_secs(20), asked.recv()).await;
    assert!(
        matches!(&heard, Ok(Ok(crate::Request::Reconnect(t))) if t == ACME),
        "the client's restart wasn't heard: {heard:?}"
    );
    switched_off(&mut app, helper, events).await;
    let (helper, events) = switched_on(&mut app, &requests).await;
    let again = answers("10.40.1.14", Duration::from_secs(10)).await;
    assert_eq!(
        again.as_deref().ok(),
        Some(ANSWER),
        "after the restart: {again:?}"
    );

    switched_off(&mut app, helper, events).await;
    assert_eq!(app.state(ACME).as_deref(), Some("off"));
}
