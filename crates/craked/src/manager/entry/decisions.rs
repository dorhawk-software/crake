use super::*;
use crate::log::Log;
use crate::manager::decisions::{Made, STALE};

/// Two connected tunnels, `HOST` learned through nordbank by hand.
async fn routed() -> (tempfile::TempDir, Arc<Manager>, Made) {
    let dir = tempfile::tempdir().unwrap();
    let m = manager(dir.path());
    connect(&m);
    m.add_host("nordbank", HOST).await.unwrap();
    let made = last(&m.log);
    (dir, m, made)
}

fn connect(m: &Manager) {
    for name in ["nordbank", "initech"] {
        set(&m.tunnels, name, TunnelState::Connected);
        m.set_routed(name, true);
    }
}

fn last(log: &Log) -> Made {
    Made(log.recent(1).pop().unwrap().ts)
}

/// Initech answers for `HOST` too: the offer to move it.
fn offer(m: &Manager) -> Made {
    m.contested(
        "initech",
        "Initech",
        "nordbank",
        "git.example",
        HOST.parse().unwrap(),
    );
    last(&m.log)
}

/// The decision holds: only the pause stops it.
fn holds(reply: Result<String>) {
    assert_eq!(
        reply.unwrap_err().to_string(),
        crake_proto::route_actions_paused()
    );
}

fn stale(reply: Result<String>) {
    assert_eq!(reply.unwrap_err().to_string(), STALE);
}

#[tokio::test]
async fn a_current_decision_reaches_only_the_pause() {
    let (_dir, m, made) = routed().await;
    let offered = offer(&m);
    let before = m.log.recent(100).len();
    holds(m.undo_at(&made).await);
    holds(m.move_at(&offered, "initech").await);
    assert_eq!(
        m.owner_of(HOST.parse::<IpAddr>().unwrap(), "").as_deref(),
        Some("nordbank")
    );
    assert_eq!(
        m.log.recent(100).len(),
        before,
        "nothing was changed or logged"
    );
}

#[tokio::test]
async fn a_decision_answers_only_its_own_question() {
    let (_dir, m, made) = routed().await;
    let offered = offer(&m);
    stale(m.undo_at(&Made("missing".into())).await);
    stale(m.undo_at(&offered).await);
    stale(m.move_at(&made, "initech").await);
    stale(m.move_at(&offered, "nordbank").await);
}

#[tokio::test]
async fn a_later_decision_replaces_an_earlier_one() {
    let (_dir, m, made) = routed().await;
    let offered = offer(&m);
    m.add_host("nordbank", HOST).await.unwrap();
    stale(m.undo_at(&made).await);
    stale(m.move_at(&offered, "initech").await);
    holds(m.undo_at(&last(&m.log)).await);
}

#[tokio::test]
async fn a_host_forgotten_or_pinned_since_is_not_undone() {
    let (_dir, m, made) = routed().await;
    m.forget("nordbank", HOST).await.unwrap();
    stale(m.undo_at(&made).await);
    m.add_host("nordbank", HOST).await.unwrap();
    let again = last(&m.log);
    let network = "192.0.2.0/24".parse().unwrap();
    m.hosts
        .lock()
        .unwrap()
        .tunnel("nordbank")
        .pinned
        .insert(network);
    stale(m.undo_at(&again).await);
}

#[tokio::test]
async fn a_tunnel_switched_off_changed_or_reconnected_ends_its_decisions() {
    for change in [
        (|e: &mut Entry| e.state = TunnelState::Off) as fn(&mut Entry),
        |e| e.routed = false,
        |e| e.lost_at = Some(1),
        |e| e.ups += 1,
        |e| e.generation = Arc::new(()),
    ] {
        for name in ["nordbank", "initech"] {
            let (_dir, m, _) = routed().await;
            let offered = offer(&m);
            change(m.tunnels.lock().unwrap().get_mut(name).unwrap());
            stale(m.move_at(&offered, "initech").await);
        }
    }
}

#[tokio::test]
async fn a_restart_or_a_cleared_log_forgets_every_decision() {
    let (dir, m, made) = routed().await;
    drop(m);
    let next = manager(dir.path());
    connect(&next);
    assert_eq!(last(&next.log), made, "the log still shows it");
    stale(next.undo_at(&made).await);
    next.add_host("nordbank", HOST).await.unwrap();
    let made = last(&next.log);
    next.clear_log();
    stale(next.undo_at(&made).await);
}

#[tokio::test]
async fn a_move_keeps_to_the_other_tunnels_scope() {
    let (_dir, m, _) = routed().await;
    let offered = offer(&m);
    let name = "initech";
    m.tunnels
        .lock()
        .unwrap()
        .get_mut(name)
        .unwrap()
        .config
        .managed = Some(crate::policy::Managed {
        file: "initech.toml".into(),
        organisation: "Initech IT".into(),
        learning: crate::policy::Learning::FullTunnel,
        sign_in: None,
    });
    let error = m.move_at(&offered, "initech").await.unwrap_err();
    assert!(error.to_string().contains("full tunnel"), "{error}");
}

#[tokio::test]
async fn a_host_on_the_never_list_is_not_moved() {
    let (_dir, m, _) = routed().await;
    let offered = offer(&m);
    m.set_setting("never", HOST).await.unwrap();
    // It left its tunnel when it was listed: the offer is no longer about
    // anything.
    stale(m.move_at(&offered, "initech").await);
    let moved = m.move_hosts("nordbank", "initech", &[HOST]).await;
    let error = moved.unwrap_err();
    assert!(
        error.to_string().contains("never goes through a tunnel"),
        "{error}"
    );
}

#[tokio::test]
async fn two_decisions_at_one_moment_name_neither() {
    let (_dir, m, made) = routed().await;
    let mut twin = m.log.recent(1).pop().unwrap();
    twin.hosts = vec![OTHER.into()];
    m.issue(twin);
    stale(m.undo_at(&made).await);
}

/// Edited in Settings, a tunnel may be another one under the same name.
#[tokio::test]
async fn an_edited_tunnel_ends_its_decisions() {
    let (_dir, m, _) = routed().await;
    let fields = HashMap::from([
        ("display_name".to_owned(), "Home lab".to_owned()),
        ("gateway".to_owned(), "vpn.home.example".to_owned()),
        ("protocol".to_owned(), "anyconnect".to_owned()),
    ]);
    let own = m.add_tunnel(&fields).unwrap();
    set(&m.tunnels, &own, TunnelState::Connected);
    m.set_routed(&own, true);
    m.add_host(&own, OTHER).await.unwrap();
    let made = last(&m.log);
    holds(m.undo_at(&made).await);
    m.update_tunnel(&own, &fields).await.unwrap();
    stale(m.undo_at(&made).await);
}
