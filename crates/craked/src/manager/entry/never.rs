use super::*;
use crate::log::Log;

const NETWORK: &str = "192.0.2.0/24";

/// Both tunnels up, and nordbank sends what it's told by hand.
async fn up() -> (tempfile::TempDir, Arc<Manager>) {
    let dir = tempfile::tempdir().unwrap();
    let m = manager(dir.path());
    set(&m.tunnels, "nordbank", TunnelState::Connected);
    m.set_routed("nordbank", true);
    (dir, m)
}

fn learned(hosts: &Mutex<HostStore>) -> usize {
    let mut store = hosts.lock().unwrap();
    store.tunnel("nordbank").learned.len()
}

fn said(log: &Log) -> String {
    log.recent(1).pop().unwrap().message
}

/// Issue #35: a learned host put on the list leaves its tunnel at once,
/// and stays out when the tunnel's routes are laid again.
#[tokio::test]
async fn a_learned_host_leaves_when_its_listed() {
    let (_dir, m) = up().await;
    m.add_host("nordbank", HOST).await.unwrap();
    m.add_host("nordbank", OTHER).await.unwrap();
    m.set_setting("never", HOST).await.unwrap();
    assert_eq!(learned(&m.hosts), 1, "the other one stays");
    assert_eq!(said(&m.log), format!("Stopped sending {HOST} through nordbank."));
    m.set_setting("never", "").await.unwrap();
    assert_eq!(learned(&m.hosts), 1, "learned again only when it's needed");
}

/// By the name it was learned under, too.
#[tokio::test]
async fn a_name_on_the_list_lets_its_host_go() {
    let (_dir, m) = up().await;
    let addr: IpAddr = HOST.parse().unwrap();
    let name = Some("git.nordbank.internal");
    m.learn_one("nordbank", addr, name, crate::hosts::How::Dns)
        .await
        .unwrap();
    m.set_setting("never", "**.nordbank.internal").await.unwrap();
    assert_eq!(learned(&m.hosts), 0);
    let msg = "Stopped sending git.nordbank.internal through nordbank.";
    assert_eq!(said(&m.log), msg);
    assert!(!m.asks_tunnels("git.nordbank.internal"), "public DNS says");
    assert!(m.asks_tunnels("git.initech.example"));
}

/// A pin goes direct at once, stays saved, and works again off the list.
#[tokio::test]
async fn a_pin_waits_while_its_listed() {
    let (_dir, m) = up().await;
    m.pin("nordbank", HOST).await.unwrap();
    m.set_setting("never", HOST).await.unwrap();
    assert_eq!(m.pins("nordbank").unwrap(), Vec::new());
    assert_eq!(said(&m.log), format!("Stopped sending {HOST} through nordbank."));
    assert!(m.pin("nordbank", OTHER).await.is_ok(), "others are as before");
    m.set_setting("never", "").await.unwrap();
    assert_eq!(m.pins("nordbank").unwrap().len(), 2);
    assert_eq!(said(&m.log), format!("Sending {HOST} through nordbank again."));
}

/// Unpinned while it's listed, it isn't learned instead; and what's listed
/// can't be pinned.
#[tokio::test]
async fn nothing_listed_comes_back_by_a_pin() {
    let (_dir, m) = up().await;
    m.pin("nordbank", HOST).await.unwrap();
    m.set_setting("never", HOST).await.unwrap();
    m.unpin("nordbank", HOST).await.unwrap();
    assert_eq!(learned(&m.hosts), 0);
    let why = m.pin("nordbank", HOST).await.unwrap_err().to_string();
    assert!(why.contains("never goes through a tunnel"), "{why}");
}

/// A pinned network goes around a listed host in it, and only it.
#[tokio::test]
async fn a_pinned_network_goes_around_a_listed_host() {
    let (_dir, m) = up().await;
    m.pin("nordbank", NETWORK).await.unwrap();
    m.set_setting("never", HOST).await.unwrap();
    let pins = m.pins("nordbank").unwrap();
    let direct = |ip: &Ipv4Addr| !pins.iter().any(|p| p.contains(*ip));
    let all = (0..=255).map(|n| Ipv4Addr::new(192, 0, 2, n));
    let listed: Ipv4Addr = HOST.parse().unwrap();
    assert_eq!(all.filter(direct).collect::<Vec<_>>(), [listed]);
    assert_eq!(said(&m.log), format!("Stopped sending {HOST} through nordbank."));
    m.set_setting("never", "").await.unwrap();
    assert_eq!(m.pins("nordbank").unwrap(), [NETWORK.parse().unwrap()]);
}
