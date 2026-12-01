//! Public hosts and the tunnels: one that only looked stuck isn't learned.

use super::*;

/// A minute of trouble on the local network (seen 2026-10-15, after a wake
/// from sleep): two hosts answered neither directly nor through a tunnel,
/// and the next public host that didn't answer directly but did through a
/// company's tunnel was learned there for a week. While other hosts answer
/// nowhere, a public address isn't learned (it's tried again a minute
/// later); a private one is, as it can't be reached directly anyway.
#[tokio::test(flavor = "multi_thread")]
async fn a_public_host_isnt_learned_while_the_network_is_in_trouble() {
    if std::env::var("CRAKE_NETNS_TEST").as_deref() != Ok("1") {
        eprintln!("skipped: set CRAKE_NETNS_TEST=1 inside a throwaway network namespace");
        return;
    }
    let Probe {
        mgr,
        world,
        stop,
        responder,
        _dir: dir,
        _srv,
    } = start_probe(false).await;
    {
        let mut w = world.lock().unwrap();
        for a in ["198.51.100.20", "198.51.100.23", "10.70.0.9"] {
            w.behind_tunnel.insert(a.parse().unwrap());
        }
    }
    let path = dir.path().join("log");
    tokio::task::spawn_blocking(move || {
        let log = || std::fs::read_to_string(&path).unwrap();
        let learned = |a: &str| sh("nft list set inet crake learned_acme").contains(a);
        let wait_for = |line: String| {
            let end = Instant::now() + Duration::from_secs(15);
            while !log().contains(&line) {
                assert!(Instant::now() < end, "never: {line}\n{}", log());
                std::thread::sleep(Duration::from_millis(100));
            }
        };
        // A good minute: a public host only the tunnel reaches is learned.
        let _ = connect("198.51.100.23", 443, Duration::from_secs(1));
        wait_for("Sent 198.51.100.23 through ACME.".into());
        // Then two hosts answer nowhere.
        for a in ["198.51.100.21", "198.51.100.22"] {
            let _ = connect(a, 443, Duration::from_secs(1));
        }
        for a in ["198.51.100.21", "198.51.100.22"] {
            wait_for(format!("Left {a} alone."));
        }
        // Now a public host the tunnel answers for isn't learned...
        let _ = connect("198.51.100.20", 443, Duration::from_secs(1));
        wait_for("Left 198.51.100.20 alone.".into());
        assert!(!learned("198.51.100.20"));
        assert!(log().contains("the network itself"), "{}", log());
        // ...and a private one is.
        let _ = connect("10.70.0.9", 443, Duration::from_secs(1));
        wait_for("Sent 10.70.0.9 through ACME.".into());
        assert!(learned("10.70.0.9"));
    })
    .await
    .unwrap();
    mgr.shutdown().await;
    stop.store(true, Ordering::Relaxed);
    responder.join().unwrap();
}

/// One connection to a public host got no answer (its SYNs lost, seen
/// 2026-10-15 with api.anthropic.com on a working Wi-Fi), and a company's
/// tunnel answered: Crake learned it there, and the chat on it broke when
/// that tunnel's session expired. A public host is tried directly once
/// more; answering, it's left alone.
#[tokio::test(flavor = "multi_thread")]
async fn a_public_host_that_answers_directly_on_a_second_try_isnt_learned() {
    if std::env::var("CRAKE_NETNS_TEST").as_deref() != Ok("1") {
        eprintln!("skipped: set CRAKE_NETNS_TEST=1 inside a throwaway network namespace");
        return;
    }
    let Probe {
        mgr,
        world,
        stop,
        responder,
        _dir: dir,
        _srv,
    } = start_probe(false).await;
    {
        let mut w = world.lock().unwrap();
        // Answers through the tunnel too, as any public host would.
        w.behind_tunnel.insert("198.51.100.30".parse().unwrap());
        w.flaky_direct.insert("198.51.100.30".parse().unwrap());
        // One no tunnel answers for.
        w.flaky_direct.insert("198.51.100.31".parse().unwrap());
    }
    let path = dir.path().join("log");
    tokio::task::spawn_blocking(move || {
        let log = || std::fs::read_to_string(&path).unwrap();
        let _ = connect("198.51.100.31", 443, Duration::from_secs(1));
        let _ = connect("198.51.100.30", 443, Duration::from_secs(1));
        let end = Instant::now() + Duration::from_secs(15);
        while !log().contains("Left 198.51.100.30 alone.") {
            assert!(Instant::now() < end, "never left alone:\n{}", log());
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(log().contains("answered directly"), "{}", log());
        // Answered directly, and by no tunnel: nothing to say (until
        // 2026-12-01 "Refused directly, and no answer through ACME").
        assert!(!log().contains("198.51.100.31"), "{}", log());
        assert!(!sh("nft list set inet crake learned_acme").contains("198.51.100.30"));
    })
    .await
    .unwrap();
    mgr.shutdown().await;
    stop.store(true, Ordering::Relaxed);
    responder.join().unwrap();
}

/// A public host learned by mistake (through a company's tunnel, after one
/// lost connection) is tried directly within the hour: answering, it's
/// forgotten and said; one that answers only through the tunnel stays, and
/// so does one whose web server answers but not the port it was learned on.
#[tokio::test(flavor = "multi_thread")]
async fn a_public_host_learned_by_mistake_goes_direct_again() {
    if std::env::var("CRAKE_NETNS_TEST").as_deref() != Ok("1") {
        eprintln!("skipped: set CRAKE_NETNS_TEST=1 inside a throwaway network namespace");
        return;
    }
    let p = start_probe(false).await;
    {
        let mut w = p.world.lock().unwrap();
        // Two public hosts only the tunnel answers for, for now.
        w.behind_tunnel.insert("198.51.100.40".parse().unwrap());
        w.behind_tunnel.insert("198.51.100.41".parse().unwrap());
        w.behind_tunnel.insert("198.51.100.42".parse().unwrap());
    }
    let learned = || sh("nft list set inet crake learned_acme");
    tokio::task::spawn_blocking(move || {
        for (host, port) in [
            ("198.51.100.40", 443),
            ("198.51.100.41", 443),
            ("198.51.100.42", 5432),
        ] {
            let _ = connect(host, port, Duration::from_secs(1));
        }
        let end = Instant::now() + Duration::from_secs(20);
        while !["198.51.100.40", "198.51.100.41", "198.51.100.42"]
            .iter()
            .all(|h| learned().contains(h))
        {
            assert!(Instant::now() < end, "never learned:\n{}", learned());
            std::thread::sleep(Duration::from_millis(100));
        }
    })
    .await
    .unwrap();
    {
        // .41 answers directly now: its one lost connection is long past.
        let mut w = p.world.lock().unwrap();
        let a: IpAddr = "198.51.100.41".parse().unwrap();
        w.flaky_direct.insert(a);
        w.first_port.insert(a, 1);
        // .42's web server answers directly; its database (5432) doesn't.
        w.direct_only_on
            .insert("198.51.100.42".parse().unwrap(), 443);
    }
    p.mgr.recheck_tunnel("acme", "ACME").await;
    let set = sh("nft list set inet crake learned_acme");
    assert!(
        !set.contains("198.51.100.41"),
        "answers directly: forgotten\n{set}"
    );
    assert!(
        set.contains("198.51.100.40") && set.contains("198.51.100.42"),
        "only through the tunnel (on the port it was learned on): kept\n{set}"
    );
    let log = std::fs::read_to_string(p._dir.path().join("log")).unwrap();
    assert!(
        log.contains("198.51.100.41 goes direct again.")
            && log.contains("had sent it through ACME"),
        "{log}"
    );
    p.mgr.shutdown().await;
    p.stop.store(true, Ordering::Relaxed);
    p.responder.join().unwrap();
}
