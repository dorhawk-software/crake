// Today's craked against the owner's rule (2026-12-25): what a tunnel owned
// never goes direct by itself. Each of these fails until craked blocks what
// a tunnel lets go of; they are run with `--ignored`.

use super::*;

#[cfg(target_os = "macos")]
const TUNNEL: &str = "nordbank";

/// Nothing keeps a host off the direct way today but its route: when there
/// is something that blocks, it counts here too.
#[cfg(target_os = "macos")]
fn held(routing: &Routing, what: &str) -> bool {
    routing.has_test_route(TUNNEL, what.parse().unwrap())
}

#[cfg(target_os = "macos")]
async fn up() -> (tempfile::TempDir, Arc<Manager>) {
    let dir = tempfile::tempdir().unwrap();
    let m = manager(dir.path());
    m.add_host(TUNNEL, HOST).await.unwrap();
    m.pin(TUNNEL, OTHER).await.unwrap();
    connect(&m).await;
    assert!(held(&m.routing, HOST) && held(&m.routing, OTHER));
    (dir, m)
}

#[cfg(target_os = "macos")]
async fn connect(m: &Arc<Manager>) {
    let info = TunnelInfo {
        device: "utun97".into(),
        ..TunnelInfo::default()
    };
    m.tunnel_up(TUNNEL, "Nordbank", info, true).await.unwrap();
}

#[cfg(target_os = "macos")]
#[tokio::test]
#[ignore = "red until craked blocks what a tunnel lets go of (v0.23)"]
async fn a_tunnel_switched_off_or_in_trouble_keeps_its_hosts() {
    for state in [TunnelState::Off, TunnelState::Trouble] {
        let (_dir, m) = up().await;
        m.finish(TUNNEL, "Nordbank", state, None).await;
        assert!(
            held(&m.routing, HOST) && held(&m.routing, OTHER),
            "{state:?}"
        );
    }
}

#[cfg(target_os = "macos")]
#[tokio::test]
#[ignore = "red until craked blocks what a tunnel lets go of (v0.23)"]
async fn a_forgotten_host_is_kept() {
    let (_dir, m) = up().await;
    m.forget(TUNNEL, HOST).await.unwrap();
    assert!(held(&m.routing, HOST));
}

#[cfg(target_os = "macos")]
#[tokio::test]
#[ignore = "red until craked blocks what a tunnel lets go of (v0.23)"]
async fn forgetting_everything_learned_keeps_it() {
    let (_dir, m) = up().await;
    m.forget_learned(TUNNEL).await.unwrap();
    assert!(held(&m.routing, HOST));
}

#[cfg(target_os = "macos")]
#[tokio::test]
#[ignore = "red until craked blocks what a tunnel lets go of (v0.23)"]
async fn an_unpinned_network_is_kept() {
    let (_dir, m) = up().await;
    let net = "198.51.100.0/24";
    m.pin(TUNNEL, net).await.unwrap();
    assert!(held(&m.routing, net));
    m.unpin(TUNNEL, net).await.unwrap();
    assert!(held(&m.routing, net));
}

#[cfg(target_os = "macos")]
#[tokio::test]
#[ignore = "red until craked blocks what a tunnel lets go of (v0.23)"]
async fn an_expired_host_is_kept() {
    let (_dir, m) = up().await;
    let addr = HOST.parse().unwrap();
    m.hosts
        .lock()
        .unwrap()
        .tunnel(TUNNEL)
        .learned
        .insert(addr, 1);
    connect(&m).await;
    assert!(held(&m.routing, HOST));
}

#[test]
#[ignore = "red until craked tells a lost hosts file from an empty one (v0.23)"]
fn a_hosts_file_that_cannot_be_read_stops_craked_from_forgetting() {
    for damaged in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hosts.json");
        if damaged {
            std::fs::write(&path, "{not json").unwrap();
        } else {
            std::fs::create_dir(&path).unwrap();
        }
        assert!(
            Manager::new(crate::config::Config {
                log_path: dir.path().join("log"),
                state_path: path,
                managed_dir: dir.path().join("managed.d"),
                probing: false,
                use_resolved: false,
                apply_network: false,
                ..Default::default()
            })
            .is_err(),
            "taken for an empty one (damaged: {damaged})"
        );
    }
}
