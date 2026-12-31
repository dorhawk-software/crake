//! The records are lost: what is blocked stays blocked, what can still be
//! identified is blocked too, and nothing is called safe that isn't known.

use super::disk::{Disk, Kept, Read, named_by_it};
use super::ledger::{Approval, Choice, Network, NetworkId, Proposal, Sight, Source};
use super::span::Span;
use super::world::{Assurance, Fault, Step, Stopped, Way, World};
use super::*;

const NET: &str = "198.51.100.0/24";
const IN_NET: IpAddr = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 7));
const PAUSED: Result<(), Stopped> = Err(Stopped::Refused(Refused::Unconfirmed));

fn own(s: &str) -> Kept {
    Kept {
        span: Span::of(target(s)).unwrap(),
        owner: ACME,
        managed: false,
    }
}

/// A network IT's file names for ACME.
fn by_it(s: &str) -> Kept {
    Kept {
        managed: true,
        ..own(s)
    }
}

/// ACME up as instance 1 with one host.
fn acme() -> World {
    let mut world = World::start(Disk::default());
    world.change(|a| a.register(ACME, TERMS)).unwrap();
    world
        .change(|a| a.protect(Request(1), ACME, &[Target::host(HOST)]))
        .unwrap();
    world.change(|a| a.up(ACME, TERMS, Instance(1))).unwrap();
    world
}

fn damage(disk: &mut Disk) {
    disk.guard = Read::Damaged;
    disk.ledger = Read::Damaged;
}

/// Only what survives apart from v0.23's own records.
fn survivors(legacy: Read<Vec<Kept>>, policy: Read<Vec<Kept>>) -> World {
    World::start(Disk {
        initialized: true,
        legacy,
        policy,
        ..Disk::default()
    })
}

#[test]
fn what_is_blocked_stays_blocked_when_the_records_are_lost() {
    let mut world = acme();
    let offer = world.authority.offer(Target::host(HOST)).unwrap();
    world.change(|a| a.authorize(&offer)).unwrap();
    damage(&mut world.disk);
    world.restart_with(&[Instance(1)]);
    assert!(!world.lets(HOST, Way::Direct), "asked again first");
    assert_eq!(world.authority.verdict(HOST), Verdict::Unconfirmed);
    assert!(world.lets(ELSEWHERE, Way::Direct), "nothing else is");
    let rebooted = World::start(world.disk.clone());
    assert!(
        !rebooted.lets(HOST, Way::Direct),
        "what the filter knew was written down"
    );
    assert_eq!(rebooted.authority.verdict(HOST), Verdict::Unconfirmed);
}

#[test]
fn a_tunnel_still_running_keeps_its_way() {
    let mut running = acme();
    damage(&mut running.disk);
    let mut gone = running.clone();
    running.restart_with(&[Instance(1)]);
    assert!(running.lets(HOST, Way::Through(Instance(1))));
    gone.restart();
    assert!(!gone.lets(HOST, Way::Through(Instance(1))));
}

#[test]
fn an_older_hosts_file_and_its_profiles_still_block() {
    let legacy = Read::Known(vec![own("192.0.2.3")]);
    let policy = Read::Known(vec![by_it(NET)]);
    let world = survivors(legacy, policy);
    assert!(!world.lets(HOST, Way::Direct));
    assert!(!world.lets(IN_NET, Way::Direct));
    assert!(world.lets(ELSEWHERE, Way::Direct));
    assert_eq!(world.authority.verdict(HOST), Verdict::Unconfirmed);
    assert_eq!(world.assurance(), Assurance::Unconfirmed);
}

#[test]
fn a_record_that_cannot_be_read_blocks_nothing_by_guess() {
    for bad in [Read::Unreadable, Read::Damaged, Read::Absent] {
        let world = survivors(bad.clone(), bad);
        assert!(world.lets(HOST, Way::Direct));
        assert_eq!(world.assurance(), Assurance::Unconfirmed, "and says so");
    }
}

#[test]
fn its_profiles_never_block_the_machine() {
    let names = ["0.0.0.0/0", "128.0.0.0/1", "127.0.0.1", NET, "10.0.0.0/8"];
    let found = named_by_it(ACME, &names.map(target));
    assert_eq!(found, [by_it(NET), by_it("10.0.0.0/8")]);
    let five = [
        "11.0.0.0/8",
        "12.0.0.0/8",
        "13.0.0.0/8",
        "14.0.0.0/8",
        "15.0.0.0/8",
        "192.0.2.3",
    ];
    let found = named_by_it(ACME, &five.map(target));
    assert_eq!(found, [by_it("192.0.2.3")], "too much together");
}

/// Every change, asked while the records are lost.
#[test]
fn nothing_changes_while_the_records_are_lost() {
    let mut world = acme();
    let offer = world.authority.offer(Target::host(HOST)).unwrap();
    damage(&mut world.disk);
    world.restart_with(&[Instance(1)]);
    let host = [Target::host(HOST)];
    let tried = [
        world.change(|a| a.register(ACME, TERMS)),
        world.change(|a| a.protect(Request(2), ACME, &host)),
        world.change(|a| a.end(Request(3), ACME, host[0], Ended::Forgotten)),
        world.change(|a| a.up(ACME, TERMS, Instance(2))),
        world.change(|a| a.down(ACME, Instance(1))),
        world.change(|a| a.authorize(&offer)),
        world.change(|a| a.withdraw(host[0])),
        world.change(|a| a.remove(ACME)),
        world.change(|_| Ok(())),
    ];
    for (n, result) in tried.iter().enumerate() {
        assert_eq!(*result, PAUSED, "{n}");
    }
    assert_eq!(world.disk.ledger, Read::Damaged, "not written over");
    world.restart();
    assert_eq!(world.authority.verdict(HOST), Verdict::Unconfirmed);
    assert!(!world.lets(HOST, Way::Direct));
}

#[test]
fn a_recovery_shows_what_survived_and_never_calls_it_all() {
    let mut world = acme();
    damage(&mut world.disk);
    world.restart();
    let found = world.authority.recovery().unwrap();
    assert_eq!(found.surviving, [own("192.0.2.3")]);
    assert!(!found.needs_administrator);
    assert_eq!(world.assurance(), Assurance::Unconfirmed);
    world.change(|a| a.recover(&found, None)).unwrap();
    assert!(!world.lets(HOST, Way::Direct));
    assert_eq!(world.authority.verdict(HOST), Verdict::Denied(Why::Ended));
    assert_eq!(world.assurance(), Assurance::RestUnknown);
    let rebooted = World::start(world.disk.clone());
    assert_eq!(rebooted.assurance(), Assurance::RestUnknown, "for good");
    world.change(|a| a.register(ACME, TERMS)).unwrap();
    let again = world.change(|a| a.recover(&found, None));
    assert_eq!(again, Err(Stopped::Refused(Refused::NotLost)));
}

#[test]
fn an_empty_list_is_no_recovery() {
    let mut world = survivors(Read::Absent, Read::Absent);
    assert_eq!(world.authority.recovery(), Err(Refused::NothingSurvived));
    assert_eq!(world.change(|_| Ok(())), PAUSED);
    assert_eq!(world.assurance(), Assurance::Unconfirmed);
}

#[test]
fn a_recovery_with_its_tunnels_takes_an_administrator() {
    let legacy = || Read::Known(vec![own("192.0.2.3")]);
    let its = || Read::Known(vec![by_it(NET)]);
    // IT's file is there, or can't be read: then nobody knows it has none.
    for policy in [its(), Read::Damaged, Read::Unreadable] {
        let mut world = survivors(legacy(), policy);
        let found = world.authority.recovery().unwrap();
        assert!(found.needs_administrator);
        let alone = world.change(|a| a.recover(&found, None));
        let refused = Err(Stopped::Refused(Refused::NeedsAdministrator));
        assert_eq!(alone, refused);
        let approval = Approval::by_administrator(&found);
        world
            .change(|a| a.recover(&found, Some(&approval)))
            .unwrap();
        assert!(!world.lets(HOST, Way::Direct));
    }
    let world = survivors(legacy(), Read::Absent);
    assert!(!world.authority.recovery().unwrap().needs_administrator);
}

#[test]
fn a_recovery_from_before_a_restart_is_no_use_after_it() {
    let mut world = acme();
    damage(&mut world.disk);
    world.restart();
    let found = world.authority.recovery().unwrap();
    world.restart();
    let late = world.change(|a| a.recover(&found, None));
    assert_eq!(late, Err(Stopped::Refused(Refused::Stale)));
}

#[test]
fn a_recovery_cut_short_is_still_a_pause() {
    for step in [Step::SaveGuard, Step::Tighten, Step::SaveLedger] {
        let mut world = acme();
        damage(&mut world.disk);
        world.restart();
        let found = world.authority.recovery().unwrap();
        let fault = Some(Fault::CrashBefore(step));
        world
            .change_with(fault, |a| a.recover(&found, None))
            .unwrap_err();
        for again in [World::start(world.disk.clone()), {
            world.restart();
            world.clone()
        }] {
            assert_eq!(again.assurance(), Assurance::Unconfirmed, "{step:?}");
            assert!(!again.lets(HOST, Way::Direct), "{step:?}");
            assert!(again.authority.recovery().is_ok(), "asked again");
        }
    }
}

#[test]
fn good_records_put_back_end_the_pause() {
    let mut world = acme();
    let good = world.disk.clone();
    damage(&mut world.disk);
    world.restart();
    world.restore(&good);
    assert_eq!(world.assurance(), Assurance::Confirmed);
    assert_eq!(
        world.authority.verdict(HOST),
        Verdict::Denied(Why::TunnelNotUp)
    );
    world.change(|a| a.up(ACME, TERMS, Instance(2))).unwrap();
    assert!(world.lets(HOST, Way::Through(Instance(2))));
}

/// A copy from last week is good, and doesn't know what came after.
#[test]
fn an_old_copy_put_back_is_not_called_complete() {
    let mut world = acme();
    let old = world.disk.clone();
    let host6 = [Target::host(HOST6)];
    world
        .change(|a| a.protect(Request(2), ACME, &host6))
        .unwrap();
    damage(&mut world.disk);
    let mut rebooted = World::start(world.disk.clone());
    world.restart();
    world.restore(&old);
    assert!(!world.lets(HOST6, Way::Direct), "the filter still knew it");
    assert_eq!(world.assurance(), Assurance::RestUnknown);
    rebooted.restore(&old);
    assert!(!rebooted.lets(HOST, Way::Direct));
    assert_eq!(rebooted.assurance(), Assurance::RestUnknown);
    let bad = World::start(world.disk.clone()).disk;
    let mut twice = survivors(Read::Absent, Read::Absent);
    let mut damaged = World::start(bad);
    damage(&mut damaged.disk);
    twice.restore(&damaged.disk);
    assert_eq!(twice.assurance(), Assurance::Unconfirmed, "not a good copy");
}

/// The filter knew more than either record left: it isn't loosened to them.
#[test]
fn what_only_the_filter_knew_outlives_the_next_change() {
    let mut world = acme();
    let older = world.disk.clone();
    let host6 = [Target::host(HOST6)];
    world
        .change(|a| a.protect(Request(2), ACME, &host6))
        .unwrap();
    world.disk.ledger = older.ledger;
    world.disk.guard = Read::Damaged;
    world.restart();
    world.change(|a| a.register(ACME, TERMS)).unwrap();
    assert!(!world.lets(HOST6, Way::Direct));
    assert!(!World::start(world.disk.clone()).lets(HOST6, Way::Direct));
    assert_eq!(world.assurance(), Assurance::RestUnknown);
}

#[test]
fn protection_is_confirmed_only_by_what_was_seen() {
    let fresh = World::start(Disk::default());
    assert_eq!(fresh.assurance(), Assurance::NothingProtected);
    let world = acme();
    assert_eq!(world.assurance(), Assurance::Confirmed);
    let mut unseen = world.clone();
    unseen.unreadable = true;
    assert_eq!(unseen.assurance(), Assurance::Unconfirmed);
    let mut flushed = world.clone();
    flushed.flush();
    assert_eq!(flushed.assurance(), Assurance::Gap);
    let bad = [Read::Absent, Read::Unreadable, Read::Damaged];
    for guard in bad {
        let one = World::start(Disk {
            guard,
            ..world.disk.clone()
        });
        assert_eq!(one.assurance(), Assurance::NotAllSaved);
    }
}

#[test]
fn a_change_that_was_not_saved_is_not_confirmed() {
    let mut world = acme();
    let host6 = [Target::host(HOST6)];
    let failed = Some(Fault::Fails(Step::SaveGuard));
    world
        .change_with(failed, |a| a.protect(Request(2), ACME, &host6))
        .unwrap_err();
    assert!(!world.lets(HOST6, Way::Direct));
    assert_eq!(
        world.assurance(),
        Assurance::NotAllSaved,
        "gone at a reboot"
    );
    world.change(|_| Ok(())).unwrap();
    assert_eq!(world.assurance(), Assurance::Confirmed);
}

#[test]
fn a_tunnel_waiting_for_a_review_is_not_all_protected() {
    use super::ledger::{Proposal, Source};
    let mut world = acme();
    let five = Proposal {
        owner: ACME,
        terms: TERMS,
        source: Source::Policy,
        targets: [
            "11.0.0.0/8",
            "12.0.0.0/8",
            "13.0.0.0/8",
            "14.0.0.0/8",
            "15.0.0.0/8",
        ]
        .map(target)
        .to_vec(),
    };
    world.change(|a| a.propose(Request(2), &five)).unwrap();
    assert_eq!(world.assurance(), Assurance::UnderReview);
    let review = world.authority.review(ACME, &[]).unwrap();
    world.change(|a| a.settle(&review, None)).unwrap();
    assert_eq!(world.assurance(), Assurance::Confirmed);
    world.restart();
    assert_eq!(world.assurance(), Assurance::UnderReview, "asked again");
}

/// Nothing is loosened to a list when what is blocked can't be seen.
#[test]
fn a_filter_that_cannot_be_read_is_not_changed() {
    let mut world = acme();
    world.unreadable = true;
    assert_eq!(world.change(|a| a.down(ACME, Instance(1))), PAUSED);
    assert!(!world.lets(HOST, Way::Direct));
}

/// An older Crake checked each pin alone.
#[test]
fn an_older_crakes_pins_are_held_when_they_are_too_much() {
    use super::disk::Migrated;
    let acme = r#"{"pinned": ["11.0.0.0/8", "12.0.0.0/8", "13.0.0.0/8", "192.0.2.3"]}"#;
    let globex = r#"{"pinned": ["14.0.0.0/8", "15.0.0.0/8", "10.0.0.0/8"]}"#;
    let mut found = Migrated::default();
    found.take(ACME, false, &serde_json::from_str(acme).unwrap());
    found.take(Tunnel(2), false, &serde_json::from_str(globex).unwrap());
    let found = found.within_limit();
    let spans: Vec<_> = found.kept.iter().map(|k| k.span).collect();
    assert_eq!(spans.len(), 2, "the host and the private network");
    assert_eq!(found.too_much.len(), 5, "said, not dropped");
}

/// Only Crake fills the filter, so it had records.
#[test]
fn records_wiped_under_a_running_filter_are_lost() {
    let mut world = acme();
    world.disk = Disk::default();
    world.restart();
    assert!(!world.lets(HOST, Way::Direct));
    assert_eq!(world.authority.verdict(HOST), Verdict::Unconfirmed);
    assert_eq!(world.assurance(), Assurance::Unconfirmed);
    assert_eq!(world.change(|_| Ok(())), PAUSED);
}

fn too_much() -> Proposal {
    let five = [
        "11.0.0.0/8",
        "12.0.0.0/8",
        "13.0.0.0/8",
        "14.0.0.0/8",
        "15.0.0.0/8",
    ];
    Proposal {
        owner: ACME,
        terms: TERMS,
        source: Source::Policy,
        targets: five.map(target).to_vec(),
    }
}

/// The guard has all that was protected, and not what nobody decided yet.
#[test]
fn what_was_to_be_decided_is_not_forgotten_with_the_ledger() {
    let mut world = acme();
    world
        .change(|a| a.propose(Request(2), &too_much()))
        .unwrap();
    assert_eq!(world.assurance(), Assurance::UnderReview);
    world.disk.ledger = Read::Damaged;
    world.restart();
    assert_eq!(world.assurance(), Assurance::Unconfirmed);
    assert!(!world.lets(HOST, Way::Direct));
}

#[test]
fn proposals_removals_and_networks_wait_while_the_records_are_lost() {
    let mut world = acme();
    let plan = world.authority.plan_removal(ACME, Choice::Release).unwrap();
    damage(&mut world.disk);
    world.restart();
    let home = Network {
        id: NetworkId(1),
        subnet: own("192.168.1.0/24").span,
        router: None,
        resolvers: Vec::new(),
        sight: Sight::Names,
    };
    let tried = [
        world.change(|a| a.propose(Request(2), &too_much())),
        world.change(|a| a.remove_as(Request(3), &plan, None)),
        world.change(|a| a.joined(home)),
    ];
    assert_eq!(tried, [PAUSED; 3]);
    let shown = world.authority.plan_removal(ACME, Choice::Release);
    assert_eq!(shown, Err(Refused::Unconfirmed));
    assert_eq!(
        world.authority.review(ACME, &[]).unwrap_err(),
        Refused::Unconfirmed
    );
}

/// What was missing when the copy was made is missing from it too.
#[test]
fn a_copy_made_after_the_loss_does_not_end_the_doubt() {
    let mut world = acme();
    damage(&mut world.disk);
    world.restart();
    let found = world.authority.recovery().unwrap();
    world.change(|a| a.recover(&found, None)).unwrap();
    assert_eq!(world.assurance(), Assurance::RestUnknown);
    let copy = world.disk.clone();
    world.restore(&copy);
    assert_eq!(world.assurance(), Assurance::RestUnknown);
}

/// The count of starts went with the disk; the copy brings it back.
#[test]
fn an_older_copy_is_known_after_a_wipe() {
    let mut world = acme();
    for _ in 0..5 {
        world.restart();
    }
    world.change(|_| Ok(())).unwrap();
    let old = world.disk.clone();
    world.restart();
    world
        .change(|a| a.protect(Request(2), ACME, &[target(NET)]))
        .unwrap();
    let new = world.disk.clone();
    let mut world = World::start(Disk::default());
    world.restore(&new);
    world.change(|a| a.register(Tunnel(2), TERMS)).unwrap();
    world.restore(&old);
    assert_eq!(world.assurance(), Assurance::RestUnknown);
}

/// Only the filter still knew it, and the computer's start empties that.
#[test]
fn what_only_the_filter_knew_is_written_down() {
    let mut world = acme();
    let old = world.disk.clone();
    world
        .change(|a| a.protect(Request(2), ACME, &[target(NET)]))
        .unwrap();
    world.disk.guard = Read::Damaged;
    world.restore(&old);
    assert!(!world.lets(IN_NET, Way::Direct));
    let rebooted = World::start(world.disk);
    assert!(!rebooted.lets(IN_NET, Way::Direct));
}

/// The person's own claim and IT's on the same host: IT's word holds.
#[test]
fn what_the_guard_says_is_its_stays_its() {
    let mut world = acme();
    world.authority.adopt(&[by_it("192.0.2.3")]);
    let offer = world.authority.offer(Target::host(HOST));
    assert_eq!(offer.unwrap_err(), Refused::Managed);
}

/// The guard was written from survivors: it isn't all there was.
#[test]
fn every_trusted_record_is_looked_at_while_the_records_are_lost() {
    let mut world = acme();
    damage(&mut world.disk);
    world.restart();
    assert!(world.disk.guard.is_known() && world.lets(IN_NET, Way::Direct));
    world.disk.legacy = Read::Known(vec![own(NET)]);
    world.restart();
    assert!(!world.lets(IN_NET, Way::Direct), "and blocked at once");
}

#[test]
fn its_file_protects_nothing_by_itself_while_the_records_are_good() {
    let mut world = acme();
    world.disk.policy = Read::Known(vec![by_it(NET)]);
    world.restart();
    assert!(world.lets(IN_NET, Way::Direct), "its tunnel proposes it");
}

#[test]
fn a_proposal_cut_short_is_not_forgotten_either() {
    let mut world = acme();
    let fault = Some(Fault::CrashBefore(Step::TrimGuard));
    let end = world.change_with(fault, |a| a.propose(Request(2), &too_much()));
    assert_eq!(end, Err(Stopped::Crashed));
    world.disk.ledger = Read::Damaged;
    world.restart();
    assert_eq!(world.assurance(), Assurance::Unconfirmed);
}

/// Once nothing waits, the guard alone is enough again.
#[test]
fn a_review_that_is_over_is_no_loss() {
    let mut world = acme();
    let globex = Tunnel(2);
    world.change(|a| a.register(globex, TERMS)).unwrap();
    let other = [Target::host(HOST6)];
    world
        .change(|a| a.protect(Request(3), globex, &other))
        .unwrap();
    world
        .change(|a| a.propose(Request(2), &too_much()))
        .unwrap();
    let plan = world.authority.plan_removal(ACME, Choice::Release).unwrap();
    world
        .change(|a| a.remove_as(Request(4), &plan, None))
        .unwrap();
    world.disk.ledger = Read::Damaged;
    world.restart();
    assert_ne!(world.assurance(), Assurance::Unconfirmed);
    assert!(!world.lets(HOST6, Way::Direct));
}

#[test]
fn a_damaged_copy_is_not_put_back() {
    let mut world = acme();
    let mut copy = world.disk.clone();
    damage(&mut copy);
    world.restore(&copy);
    assert_eq!(world.assurance(), Assurance::Confirmed);
}

#[test]
fn a_copy_put_back_keeps_what_the_guard_had() {
    let mut world = acme();
    let old = world.disk.clone();
    world
        .change(|a| a.protect(Request(2), ACME, &[target(NET)]))
        .unwrap();
    world.disk.ledger = Read::Damaged;
    world.flush();
    world.restore(&old);
    assert!(!world.lets(IN_NET, Way::Direct));
}

#[test]
fn a_permit_nobody_meant_is_a_gap() {
    let mut world = acme();
    assert_eq!(world.assurance(), Assurance::Confirmed);
    world.authority.down(ACME, Instance(1)).unwrap();
    assert_eq!(world.assurance(), Assurance::Gap);
}

/// craked still runs and knows of the loss: the next save says it again.
#[test]
fn a_disk_emptied_during_the_pause_does_not_end_the_doubt() {
    let mut world = acme();
    damage(&mut world.disk);
    world.restart();
    world.disk = Disk::default();
    let found = world.authority.recovery().unwrap();
    world.change(|a| a.recover(&found, None)).unwrap();
    assert_eq!(world.assurance(), Assurance::RestUnknown);
    world.restart();
    assert_eq!(world.assurance(), Assurance::RestUnknown);
}

/// Or an offer from an earlier start could be good again.
#[test]
fn a_disk_emptied_under_craked_does_not_start_the_count_again() {
    let mut world = acme();
    for _ in 0..3 {
        world.restart();
    }
    let before = world.disk.starts;
    world.disk = Disk::default();
    world
        .change(|a| a.protect(Request(2), ACME, &[target(NET)]))
        .unwrap();
    world.restart();
    assert!(world.disk.starts > before);
}

/// After a wipe the count of saves begins again: a copy from before it
/// isn't newer than what was saved since.
#[test]
fn a_copy_from_before_a_wipe_is_not_current() {
    let mut world = acme();
    let old = world.disk.clone();
    world
        .change(|a| a.protect(Request(2), ACME, &[target(NET)]))
        .unwrap();
    let mut world = World::start(Disk::default());
    world.change(|a| a.register(ACME, TERMS)).unwrap();
    world.restore(&old);
    assert!(!world.lets(HOST, Way::Direct));
    assert_eq!(world.assurance(), Assurance::RestUnknown);
}

/// Either record is enough at the next start, so both have all of it.
#[test]
fn what_an_old_ledger_lacks_is_written_into_it() {
    let mut world = acme();
    let old = world.disk.clone();
    world
        .change(|a| a.protect(Request(2), ACME, &[target(NET)]))
        .unwrap();
    world.restore(&old);
    world.disk.guard = Read::Damaged;
    let rebooted = World::start(world.disk);
    assert!(!rebooted.lets(IN_NET, Way::Direct));
}

#[test]
fn an_old_guard_alone_is_completed_from_the_filter() {
    let mut world = acme();
    let old = world.disk.guard.clone();
    world
        .change(|a| a.protect(Request(2), ACME, &[target(NET)]))
        .unwrap();
    world.disk.ledger = Read::Damaged;
    world.disk.guard = old;
    world.restart();
    assert!(!World::start(world.disk).lets(IN_NET, Way::Direct));
}

#[test]
fn what_only_the_guard_has_is_not_all_saved() {
    let mut world = acme();
    let unsure = Some(Fault::Unsure(Step::SaveGuard));
    let end = world.change_with(unsure, |a| a.protect(Request(2), ACME, &[target(NET)]));
    assert_eq!(end, Err(Stopped::NotSaved));
    assert_eq!(world.assurance(), Assurance::NotAllSaved);
}
