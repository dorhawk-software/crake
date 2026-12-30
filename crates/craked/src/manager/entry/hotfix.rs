use super::*;

async fn seeded() -> (tempfile::TempDir, Arc<Manager>) {
    let dir = tempfile::tempdir().unwrap();
    let m = manager(dir.path());
    m.add_host("nordbank", HOST).await.unwrap();
    (dir, m)
}

#[derive(Debug, PartialEq)]
struct Snapshot {
    memory_json: String,
    file_json: String,
    log_json: String,
}

fn snapshot(m: &Manager) -> Snapshot {
    let store = m.hosts.lock().unwrap();
    Snapshot {
        memory_json: serde_json::to_string(&store.tunnels).unwrap(),
        file_json: std::fs::read_to_string(&m.cfg.state_path).unwrap(),
        log_json: serde_json::to_string(&m.log.recent(100)).unwrap(),
    }
}

#[tokio::test]
async fn offline_destination_cannot_take_ownership() {
    let (_dir, m) = seeded().await;
    let before = snapshot(&m);
    let reply = m.move_hosts("nordbank", "initech", &[HOST]).await;
    assert!(reply.is_err(), "offline destination accepted: {reply:?}");
    assert_eq!(snapshot(&m), before);
}

#[tokio::test]
async fn connected_move_and_replay_leave_the_source_intact() {
    let (_dir, m) = seeded().await;
    for name in ["nordbank", "initech"] {
        set(&m.tunnels, name, TunnelState::Connected);
        m.set_routed(name, true);
    }
    let before = snapshot(&m);
    let first = m.move_hosts("nordbank", "initech", &[HOST]).await;
    let replay = m.move_hosts("nordbank", "initech", &[HOST]).await;
    assert!(
        first.is_err() && replay.is_err(),
        "first {first:?}, replay {replay:?}"
    );
    assert_eq!(snapshot(&m), before);
}

#[tokio::test]
async fn ambiguous_undo_never_changes_part_of_a_batch() {
    let (_dir, m) = seeded().await;
    let before = snapshot(&m);
    for hosts in [[HOST, OTHER], [HOST, HOST]] {
        let reply = m.undo("nordbank", &hosts).await;
        assert!(reply.is_err(), "ambiguous Undo: {reply:?}");
        assert_eq!(snapshot(&m), before);
    }
}

#[tokio::test]
async fn old_undo_cannot_remove_a_relearned_address() {
    let (_dir, m) = seeded().await;
    // Simulate expiry without invoking the platform's socket cleanup.
    m.hosts.lock().unwrap().tunnel("nordbank").learned.clear();
    m.add_host("nordbank", HOST).await.unwrap();
    let before = snapshot(&m);
    let reply = m.undo("nordbank", &[HOST]).await;
    assert!(reply.is_err(), "old Undo matched new ownership: {reply:?}");
    assert_eq!(snapshot(&m), before);
}

#[tokio::test]
async fn replayed_redo_cannot_revive_a_direct_exception() {
    let (dir, m) = seeded().await;
    let ip = OTHER.parse::<IpAddr>().unwrap();
    {
        let mut store = m.hosts.lock().unwrap();
        store.tunnel("nordbank").direct.insert(ip);
        store.save();
    }
    let before = snapshot(&m);
    let reply = m.redo("nordbank", &[OTHER]).await;
    assert!(reply.is_err(), "unbound Redo: {reply:?}");
    assert_eq!(snapshot(&m), before);
    assert!(
        manager(dir.path())
            .hosts
            .lock()
            .unwrap()
            .tunnel("nordbank")
            .direct
            .contains(&ip)
    );
}
