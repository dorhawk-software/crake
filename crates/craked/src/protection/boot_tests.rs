//! What is left of the protection after a start, whatever the disk holds.

use super::disk::{Disk, Kept, Migrated, Read, read_hosts};
use super::ledger::Authority;
use super::span::Span;
use super::world::{Way, World};
use super::*;
use crate::hosts::TunnelHosts;

const GLOBEX: Tunnel = Tunnel(2);

fn kept(s: &str, owner: Tunnel) -> Kept {
    Kept {
        span: Span::of(target(s)).unwrap(),
        owner,
        managed: false,
    }
}

/// The only tunnel of an older Crake's hosts file.
fn only_one(path: &std::path::Path) -> TunnelHosts {
    let Read::Known(hosts) = read_hosts(path) else {
        panic!("a good file is read")
    };
    assert_eq!(hosts.len(), 1);
    hosts.into_values().next().unwrap()
}

/// A disk after ACME's host was protected.
fn saved() -> Disk {
    let mut world = World::start(Disk::default());
    world.change(|a| a.register(ACME, TERMS)).unwrap();
    world
        .change(|a| a.protect(Request(1), ACME, &[Target::host(HOST)]))
        .unwrap();
    world.disk
}

#[test]
fn either_record_alone_still_protects() {
    let bad_guard = [Read::Absent, Read::Unreadable, Read::Damaged];
    for guard in bad_guard {
        let world = World::start(Disk { guard, ..saved() });
        assert!(!world.lets(HOST, Way::Direct));
        assert!(!world.authority.may_go_direct(HOST));
    }
    let bad_ledger = [Read::Absent, Read::Unreadable, Read::Damaged];
    for ledger in bad_ledger {
        let world = World::start(Disk { ledger, ..saved() });
        assert!(!world.lets(HOST, Way::Direct));
        assert_eq!(world.authority.verdict(HOST), Verdict::Denied(Why::Ended));
    }
}

#[test]
fn losing_every_record_is_said_and_blocks_nothing_else() {
    let world = World::start(Disk {
        guard: Read::Damaged,
        ledger: Read::Absent,
        ..saved()
    });
    let mut a = world.authority.clone();
    assert_eq!(a.verdict(HOST), Verdict::Unconfirmed);
    assert!(!a.may_go_direct(ELSEWHERE), "Crake sends nothing itself");
    assert!(!a.may_release(&[HOST]));
    assert_eq!(a.register(ACME, TERMS), Err(Refused::Unconfirmed));
    assert_eq!(
        a.protect(Request(2), ACME, &[Target::host(HOST)]),
        Err(Refused::Unconfirmed)
    );
    assert_eq!(a.offer(Target::host(HOST)), Err(Refused::Unconfirmed));
    assert_eq!(a.remove(ACME), Err(Refused::Unconfirmed));
    assert!(
        world.lets(ELSEWHERE, Way::Direct),
        "the machine isn't cut off"
    );
}

#[test]
fn a_first_start_is_not_a_lost_record() {
    let first = Authority::boot(&Disk::default());
    assert_eq!(first.verdict(HOST), Verdict::Unprotected);
    let gone = Disk {
        initialized: true,
        ..Disk::default()
    };
    assert_eq!(Authority::boot(&gone).verdict(HOST), Verdict::Unconfirmed);
    for legacy in [Read::Unreadable, Read::Damaged] {
        let upgraded = Disk {
            legacy,
            ..Disk::default()
        };
        assert_eq!(
            Authority::boot(&upgraded).verdict(HOST),
            Verdict::Unconfirmed
        );
    }
}

#[test]
fn a_restart_keeps_the_protection_and_no_permission() {
    let mut world = World::start(saved());
    world.change(|a| a.up(ACME, TERMS, Instance(1))).unwrap();
    assert!(world.lets(HOST, Way::Through(Instance(1))));
    let offer = world.authority.offer(Target::host(HOST)).unwrap();
    world.change(|a| a.authorize(&offer)).unwrap();
    assert!(world.lets(HOST, Way::Direct));
    let mut craked = world.clone();
    craked.restart();
    for after in [craked, World::start(world.disk)] {
        assert!(!after.lets(HOST, Way::Direct), "asked again first");
        assert!(!after.lets(HOST, Way::Through(Instance(1))));
        assert_eq!(
            after.authority.verdict(HOST),
            Verdict::Denied(Why::TunnelNotUp)
        );
    }
}

#[test]
fn an_older_crakes_hosts_are_all_protected() {
    let text = r#"{"acme": {
        "pinned": ["198.51.100.0/24", "127.0.0.1"],
        "learned": {"192.0.2.3": 1},
        "direct": ["192.0.2.4"],
        "names": {"192.0.2.5": "git.acme.internal"},
        "answers": {"wiki.acme.internal": [["2001:db8::6"], 1]}
    }}"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hosts.json");
    std::fs::write(&path, text).unwrap();
    let mut found = Migrated::default();
    found.take(ACME, false, &only_one(&path));
    assert_eq!(found.refused, [target("127.0.0.1")], "said, not dropped");
    let world = World::start(Disk {
        legacy: Read::Known(found.kept),
        ..Disk::default()
    });
    let all = [
        HOST,
        ip("192.0.2.4"),
        ip("192.0.2.5"),
        ip("198.51.100.9"),
        ip("2001:db8::6"),
    ];
    for addr in all {
        assert!(!world.lets(addr, Way::Direct), "{addr}");
    }
    assert!(world.lets(ELSEWHERE, Way::Direct));
}

#[test]
fn an_address_two_tunnels_had_is_blocked_until_decided() {
    let legacy = Read::Known(vec![
        kept("192.0.2.0/24", ACME),
        kept("192.0.2.0/28", GLOBEX),
    ]);
    let mut a = Authority::boot(&Disk {
        legacy,
        ..Disk::default()
    });
    a.register(ACME, TERMS).unwrap();
    a.up(ACME, TERMS, Instance(1)).unwrap();
    assert_eq!(a.verdict(HOST), Verdict::Denied(Why::Contested));
    assert_eq!(a.verdict(ip("192.0.2.200")), Verdict::Denied(Why::Ended));
}

#[test]
fn a_hosts_file_that_cannot_be_read_is_not_an_empty_one() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hosts.json");
    assert!(matches!(read_hosts(&path), Read::Absent));
    std::fs::write(&path, "{not json").unwrap();
    assert!(matches!(read_hosts(&path), Read::Damaged));
    assert!(path.exists(), "left where it is");
    std::fs::rename(&path, dir.path().join("hosts.damaged")).unwrap();
    assert!(matches!(read_hosts(&path), Read::Damaged), "set aside");
    std::fs::create_dir(&path).unwrap();
    assert!(matches!(read_hosts(&path), Read::Unreadable));
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, r#"{"acme": {"pinned": ["192.0.2.3"]}}"#).unwrap();
    assert_eq!(only_one(&path).pinned.len(), 1);
}

#[test]
fn an_offer_from_before_a_restart_is_no_use_after_it() {
    let mut world = World::start(saved());
    let before = world.authority.offer(Target::host(HOST)).unwrap();
    world.restart();
    let after = world.authority.offer(Target::host(HOST)).unwrap();
    assert_eq!(world.authority.authorize(&before), Err(Refused::Stale));
    world.authority.authorize(&after).unwrap();
}
