use super::*;

#[tokio::test]
async fn failed_replacement_does_not_publish_a_pin() {
    let (dir, m) = seeded().await;
    let before = snapshot(&m);
    let saved = dir.path().join("prior");
    std::fs::rename(&m.cfg.state_path, &saved).unwrap();
    std::fs::create_dir(&m.cfg.state_path).unwrap();
    let error = m.pin("nordbank", HOST).await.unwrap_err();
    assert!(error.to_string().contains("save the host changes"));
    assert!(
        dir.path().join("hosts.tmp").is_file(),
        "the write reached replacement"
    );
    std::fs::remove_dir(&m.cfg.state_path).unwrap();
    std::fs::rename(&saved, &m.cfg.state_path).unwrap();
    assert_eq!(snapshot(&m), before);
}

#[tokio::test]
async fn failed_short_name_edits_preserve_the_old_choice() {
    let (dir, m) = seeded().await;
    m.use_short_name("nordbank", "wiki", "wiki.acme.internal")
        .await
        .unwrap();
    let before = snapshot(&m);
    std::fs::create_dir(dir.path().join("hosts.tmp")).unwrap();
    assert!(
        m.use_short_name("nordbank", "wiki", "wiki.nordbank.internal")
            .await
            .is_err()
    );
    assert!(m.forget("nordbank", "wiki").await.is_err());
    let after = snapshot(&m);
    assert_eq!(after.file_json, before.file_json);
    assert_eq!(after.memory_json, before.memory_json);
    assert!(after.log_json.contains("couldn’t confirm"));
    assert!(!after.log_json.contains("Forgot wiki."));
}

#[tokio::test]
async fn failed_follow_does_not_publish_name_ownership() {
    let (dir, m) = seeded().await;
    let host = crate::added::Name::new("wiki.acme.internal").unwrap();
    m.add("nordbank", &"wiki.acme.internal".parse().unwrap())
        .await
        .unwrap();
    let before = snapshot(&m);
    std::fs::create_dir(dir.path().join("hosts.tmp")).unwrap();
    assert!(
        m.follow_one("nordbank", &host, OTHER.parse().unwrap())
            .await
            .is_err()
    );
    assert_eq!(snapshot(&m), before);
}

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
async fn persistence_failure_rejects_learning_before_publication() {
    let (dir, m) = seeded().await;
    let before = snapshot(&m);
    std::fs::create_dir(dir.path().join("hosts.tmp")).unwrap();
    let reply = m.add_host("nordbank", OTHER).await;
    let error = reply.unwrap_err().to_string();
    assert!(error.contains("save"), "{error}");
    assert_eq!(snapshot(&m), before);
}

#[tokio::test]
async fn failed_manual_add_preserves_direct_intent() {
    let (dir, m) = seeded().await;
    {
        let mut store = m.hosts.lock().unwrap();
        store
            .tunnel("nordbank")
            .direct
            .insert(OTHER.parse().unwrap());
        store.save();
    }
    let before = snapshot(&m);
    std::fs::create_dir(dir.path().join("hosts.tmp")).unwrap();
    assert!(m.add_host("nordbank", OTHER).await.is_err());
    assert_eq!(snapshot(&m), before);
}

#[tokio::test]
async fn failed_manual_pin_is_not_published() {
    let (dir, m) = seeded().await;
    let before = snapshot(&m);
    std::fs::create_dir(dir.path().join("hosts.tmp")).unwrap();
    let what = OTHER.parse().unwrap();
    assert!(m.add("nordbank", &what).await.is_err());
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
async fn failed_host_edits_keep_the_existing_owner() {
    let (dir, m) = seeded().await;
    m.pin("nordbank", OTHER).await.unwrap();
    let before = snapshot(&m);
    std::fs::create_dir(dir.path().join("hosts.tmp")).unwrap();
    assert!(m.pin("nordbank", HOST).await.is_err());
    assert!(m.unpin("nordbank", OTHER).await.is_err());
    assert!(m.forget("nordbank", HOST).await.is_err());
    assert!(m.forget_learned("nordbank").await.is_err());
    assert_eq!(snapshot(&m), before);
}

#[tokio::test]
async fn failed_removal_keeps_the_manual_entry_and_its_pin() {
    let (dir, m) = seeded().await;
    m.add("nordbank", &OTHER.parse().unwrap()).await.unwrap();
    let before = snapshot(&m);
    std::fs::create_dir(dir.path().join("hosts.tmp")).unwrap();
    assert!(m.forget("nordbank", OTHER).await.is_err());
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
