//! Taking a tunnel away: what it had is listed, and goes nowhere without
//! one confirmation of exactly that.

use super::disk::{Disk, Read};
use super::ledger::{Approval, Authority, Choice, Proposal, Source};
use super::span::Span;
use super::world::{Fault, Step, Stopped, Way, World};
use super::*;

const GLOBEX: Tunnel = Tunnel(2);
const MANAGED: Terms = Terms {
    managed: true,
    ..TERMS
};
const RELEASE: Choice = Choice::Release;
const TO_GLOBEX: Choice = Choice::Reassign(GLOBEX);

/// ACME with a host and a network, GLOBEX with a host in that network.
fn both(acme: Terms, globex: Terms) -> Authority {
    let mut a = Authority::default();
    a.register(ACME, acme).unwrap();
    a.register(GLOBEX, globex).unwrap();
    a.protect(
        Request(1),
        ACME,
        &[Target::host(HOST), target("198.51.100.0/24")],
    )
    .unwrap();
    a
}

fn span(s: &str) -> Span {
    Span::of(target(s)).unwrap()
}

#[test]
fn a_removal_lists_everything_it_touches() {
    let mut a = both(TERMS, TERMS);
    let offer = a.offer(Target::host(HOST)).unwrap();
    a.authorize(&offer).unwrap();
    let hinted = Proposal {
        owner: ACME,
        terms: TERMS,
        source: Source::Pinned,
        targets: vec![Target::host(HOST)],
    };
    a.end(Request(2), ACME, target("198.51.100.0/24"), Ended::Expired)
        .unwrap();
    let plan = a.plan_removal(ACME, RELEASE).unwrap();
    let spans: Vec<_> = plan.affected.iter().map(|f| f.span).collect();
    assert_eq!(spans, [span("192.0.2.3"), span("198.51.100.0/24")]);
    let direct: Vec<_> = plan.affected.iter().map(|f| f.sent_direct).collect();
    assert_eq!(direct, [true, false]);
    assert!(!plan.needs_administrator);
    a.propose(Request(3), &hinted).unwrap();
    let plan = a.plan_removal(ACME, RELEASE).unwrap();
    let host = plan.affected.first().unwrap();
    assert_eq!(host.sources, [Source::Learned, Source::Pinned].into());
}

#[test]
fn without_a_confirmation_nothing_is_released() {
    let mut a = both(TERMS, TERMS);
    a.plan_removal(ACME, RELEASE).unwrap();
    assert_eq!(a.remove(ACME), Err(Refused::StillProtecting));
    assert!(!a.may_go_direct(HOST), "shown isn't confirmed");
}

#[test]
fn a_confirmed_release_lets_go_of_that_tunnels_only() {
    let mut a = both(TERMS, TERMS);
    a.protect(Request(2), GLOBEX, &[Target::host(ELSEWHERE)])
        .unwrap();
    let plan = a.plan_removal(ACME, RELEASE).unwrap();
    a.remove_as(Request(3), &plan, None).unwrap();
    assert_eq!(a.verdict(HOST), Verdict::Unprotected);
    assert!(!a.may_go_direct(ELSEWHERE));
    assert_eq!(a.up(ACME, TERMS, Instance(5)), Err(Refused::UnknownTunnel));
    a.remove_as(Request(3), &plan, None).unwrap();
    let again = a.plan_removal(ACME, RELEASE);
    assert_eq!(again, Err(Refused::UnknownTunnel));
}

#[test]
fn a_reassignment_moves_everything_and_opens_nothing() {
    let mut a = both(TERMS, TERMS);
    a.up(ACME, TERMS, Instance(1)).unwrap();
    a.up(GLOBEX, TERMS, Instance(2)).unwrap();
    a.end(Request(2), ACME, target("198.51.100.0/24"), Ended::Unpinned)
        .unwrap();
    let offer = a.offer(Target::host(HOST)).unwrap();
    a.authorize(&offer).unwrap();
    let plan = a.plan_removal(ACME, TO_GLOBEX).unwrap();
    a.remove_as(Request(3), &plan, None).unwrap();
    assert_eq!(
        a.verdict(HOST),
        Verdict::Through(Instance(2)),
        "the permission was about ACME"
    );
    let ended = a.verdict(ip("198.51.100.7"));
    assert_eq!(ended, Verdict::Denied(Why::Ended), "stays as it was");
}

#[test]
fn a_reassignment_needs_a_tunnel_that_is_there() {
    let a = both(TERMS, TERMS);
    let nowhere = a.plan_removal(ACME, Choice::Reassign(Tunnel(9)));
    assert_eq!(nowhere, Err(Refused::UnknownTunnel));
    let itself = a.plan_removal(ACME, Choice::Reassign(ACME));
    assert_eq!(itself, Err(Refused::SameTunnel));
}

/// Two windows show the same list. The first answer counts.
#[test]
fn of_two_decisions_made_at_once_the_first_counts() {
    let choices = [RELEASE, TO_GLOBEX];
    for (first, second) in [(0, 1), (1, 0)] {
        let mut a = both(TERMS, TERMS);
        let plans = choices.map(|c| a.plan_removal(ACME, c).unwrap());
        let offer = a.offer(Target::host(HOST)).unwrap();
        a.remove_as(Request(2), &plans[first], None).unwrap();
        let late = a.remove_as(Request(3), &plans[second], None);
        assert_eq!(late, Err(Refused::Stale));
        assert_eq!(a.authorize(&offer), Err(Refused::Stale));
        assert_eq!(a.may_go_direct(HOST), first == 0);
    }
}

#[test]
fn a_confirmation_is_no_use_after_a_change() {
    let mut a = both(TERMS, TERMS);
    let plan = a.plan_removal(ACME, RELEASE).unwrap();
    a.protect(Request(2), ACME, &[Target::host(HOST6)]).unwrap();
    assert_eq!(a.remove_as(Request(3), &plan, None), Err(Refused::Stale));
    assert!(!a.may_go_direct(HOST) && !a.may_go_direct(HOST6));
}

#[test]
fn a_managed_tunnel_takes_an_administrator() {
    // IT's own, one IT's destinations would go to, and one that was IT's.
    let mut was = both(MANAGED, TERMS);
    was.register(ACME, TERMS).unwrap();
    let cases = [
        (both(MANAGED, TERMS), RELEASE),
        (both(MANAGED, TERMS), TO_GLOBEX),
        (both(TERMS, MANAGED), TO_GLOBEX),
        (was, RELEASE),
    ];
    for (mut a, choice) in cases {
        let plan = a.plan_removal(ACME, choice).unwrap();
        assert!(plan.needs_administrator, "{choice:?}");
        let refused = a.remove_as(Request(2), &plan, None);
        assert_eq!(refused, Err(Refused::NeedsAdministrator));
        assert!(!a.may_go_direct(HOST));
        let approval = Approval::by_administrator(&plan);
        a.remove_as(Request(2), &plan, Some(&approval)).unwrap();
        assert_eq!(a.may_go_direct(HOST), choice == RELEASE);
    }
    let mut empty = Authority::default();
    empty.register(ACME, MANAGED).unwrap();
    assert_eq!(empty.remove(ACME), Err(Refused::NeedsAdministrator));
}

#[test]
fn an_approval_is_for_one_plan_on_one_state() {
    let mut a = both(MANAGED, TERMS);
    let release = a.plan_removal(ACME, RELEASE).unwrap();
    let moved = a.plan_removal(ACME, TO_GLOBEX).unwrap();
    let approval = Approval::by_administrator(&moved);
    let other = a.remove_as(Request(2), &release, Some(&approval));
    assert_eq!(other, Err(Refused::Stale), "approved something else");
    a.protect(Request(3), ACME, &[Target::host(HOST6)]).unwrap();
    let late = a.remove_as(Request(4), &moved, Some(&approval));
    assert_eq!(late, Err(Refused::Stale));
    let now = a.plan_removal(ACME, TO_GLOBEX).unwrap();
    let mixed = a.remove_as(Request(5), &now, Some(&approval));
    assert_eq!(mixed, Err(Refused::Stale), "the old approval, a new plan");
    assert!(!a.may_go_direct(HOST));
}

#[test]
fn its_destinations_stay_its_in_another_tunnel() {
    let mut a = both(MANAGED, TERMS);
    let plan = a.plan_removal(ACME, TO_GLOBEX).unwrap();
    a.remove_as(Request(2), &plan, Some(&Approval::by_administrator(&plan)))
        .unwrap();
    assert_eq!(a.offer(Target::host(HOST)), Err(Refused::Managed));
}

/// ACME's network and a part of it that is GLOBEX's too, from older records.
#[test]
fn what_another_tunnel_also_has_stays_protected() {
    let owned = |s: &str, owner| super::disk::Kept {
        span: span(s),
        owner,
        managed: false,
    };
    let legacy = Read::Known(vec![
        owned("192.0.2.0/24", ACME),
        owned("192.0.2.0/28", GLOBEX),
    ]);
    let mut a = Authority::boot(&Disk {
        legacy,
        ..Disk::default()
    });
    a.register(ACME, TERMS).unwrap();
    a.register(GLOBEX, TERMS).unwrap();
    assert_eq!(a.verdict(HOST), Verdict::Denied(Why::Contested));
    let plan = a.plan_removal(ACME, RELEASE).unwrap();
    let still: Vec<_> = plan
        .affected
        .iter()
        .filter(|f| f.also.contains(&GLOBEX))
        .map(|f| f.span)
        .collect();
    assert_eq!(still, [span("192.0.2.0/28")], "only that part of it");
    a.remove_as(Request(1), &plan, None).unwrap();
    assert_eq!(a.verdict(HOST), Verdict::Denied(Why::Ended));
    assert_eq!(a.verdict(ip("192.0.2.200")), Verdict::Unprotected);
}

/// What waits for a review is listed, and goes with the tunnel.
#[test]
fn what_is_under_review_is_part_of_the_removal() {
    for choice in [RELEASE, TO_GLOBEX] {
        let after = match choice {
            Choice::Release => Verdict::Unprotected,
            Choice::Reassign(_) => Verdict::UnderReview,
        };
        let mut a = both(TERMS, TERMS);
        let five = Proposal {
            owner: ACME,
            terms: TERMS,
            source: Source::Policy,
            targets: ["11.0.0.0/8", "12.0.0.0/8", "13.0.0.0/8", "14.0.0.0/8"]
                .map(target)
                .to_vec(),
        };
        a.propose(Request(2), &five).unwrap();
        let plan = a.plan_removal(ACME, choice).unwrap();
        assert_eq!(plan.under_review.len(), 4);
        a.remove_as(Request(3), &plan, None).unwrap();
        assert_eq!(a.verdict(ip("11.2.3.4")), after, "{choice:?}");
    }
}

struct Removed {
    world: World,
    end: Result<(), Stopped>,
}

fn removed(choice: Choice, fault: Option<Fault>) -> Removed {
    let mut world = World::start(Disk::default());
    world.change(|a| a.register(ACME, TERMS)).unwrap();
    world.change(|a| a.register(GLOBEX, TERMS)).unwrap();
    world
        .change(|a| a.protect(Request(1), ACME, &[Target::host(HOST)]))
        .unwrap();
    let plan = world.authority.plan_removal(ACME, choice).unwrap();
    let end = world.change_with(fault, |a| a.remove_as(Request(2), &plan, None));
    Removed { world, end }
}

/// The filter opens last, and never a part of what was confirmed.
#[test]
fn a_removal_stopped_anywhere_opens_nothing_early() {
    let mut faults = Step::ALL.map(Fault::CrashBefore).to_vec();
    faults.extend(Step::ALL.map(Fault::Fails));
    faults.extend([Step::SaveGuard, Step::SaveLedger, Step::TrimGuard].map(Fault::Unsure));
    for fault in faults {
        for choice in [RELEASE, TO_GLOBEX] {
            let Removed { mut world, end } = removed(choice, Some(fault));
            assert!(end.is_err());
            assert!(!world.lets(HOST, Way::Direct), "{choice:?} {fault:?}");
            world.restart();
            assert!(!world.lets(HOST, Way::Direct), "{fault:?}, again");
        }
    }
}

#[test]
fn a_release_opens_when_it_is_complete_and_stays_open() {
    let Removed {
        world: mut released,
        end,
    } = removed(RELEASE, None);
    assert_eq!(end, Ok(()));
    assert!(released.lets(HOST, Way::Direct));
    let rebooted = World::start(released.disk.clone());
    assert!(rebooted.lets(HOST, Way::Direct));
    released.restart();
    assert!(released.lets(HOST, Way::Direct));
    let Removed {
        world: lost_reply,
        end,
    } = removed(RELEASE, Some(Fault::ReplyLost));
    assert_eq!(end, Err(Stopped::NoReply));
    assert!(lost_reply.lets(HOST, Way::Direct));
}

/// Cut off before the ledger said so, the destinations are still ACME's
/// alone: a half-done move isn't two tunnels wanting them.
#[test]
fn a_reassignment_cut_short_leaves_one_owner() {
    for step in [Step::Tighten, Step::SaveLedger] {
        let Removed { mut world, .. } = removed(TO_GLOBEX, Some(Fault::CrashBefore(step)));
        world.restart();
        world.change(|a| a.up(ACME, TERMS, Instance(4))).unwrap();
        assert!(world.lets(HOST, Way::Through(Instance(4))), "{step:?}");
    }
    let Removed { mut world, .. } = removed(TO_GLOBEX, Some(Fault::CrashBefore(Step::TrimGuard)));
    world.restart();
    world.change(|a| a.up(GLOBEX, TERMS, Instance(4))).unwrap();
    assert!(world.lets(HOST, Way::Through(Instance(4))));
}

/// Released in the ledger, still in the guard: blocked, and it can be
/// released again although its tunnel is gone.
#[test]
fn what_a_cut_off_release_leaves_can_be_released_again() {
    let Removed { mut world, .. } = removed(RELEASE, Some(Fault::CrashBefore(Step::TrimGuard)));
    world.restart();
    assert!(!world.lets(HOST, Way::Direct));
    let plan = world.authority.plan_removal(ACME, RELEASE).unwrap();
    world
        .change(|a| a.remove_as(Request(9), &plan, None))
        .unwrap();
    assert!(world.lets(HOST, Way::Direct));
}

#[test]
fn a_confirmation_from_before_a_restart_is_no_use_after_it() {
    let mut world = World::start(Disk::default());
    world.change(|a| a.register(ACME, MANAGED)).unwrap();
    world
        .change(|a| a.protect(Request(1), ACME, &[Target::host(HOST)]))
        .unwrap();
    world.restart();
    let plan = world.authority.plan_removal(ACME, RELEASE).unwrap();
    let approval = Approval::by_administrator(&plan);
    world.restart();
    let late = world.change(|a| a.remove_as(Request(2), &plan, Some(&approval)));
    assert_eq!(late, Err(Stopped::Refused(Refused::Stale)));
}

/// Saved, and cut off before the guard let go: "done" would not be true.
#[test]
fn a_removal_cut_off_is_done_again_before_it_is_called_done() {
    let fault = Some(Fault::CrashBefore(Step::TrimGuard));
    let Removed { mut world, .. } = removed(RELEASE, fault);
    world.restart();
    let plan = world.authority.plan_removal(ACME, RELEASE).unwrap();
    assert_eq!(plan.affected.len(), 1, "still protected");
    world.restart();
    let late = world.change(|a| a.remove_as(Request(2), &plan, None));
    assert_eq!(late, Err(Stopped::Refused(Refused::Stale)));
    let plan = world.authority.plan_removal(ACME, RELEASE).unwrap();
    let done = |a: &mut Authority| a.remove_as(Request(2), &plan, None);
    world.change(done).unwrap();
    assert!(world.lets(HOST, Way::Direct));
    assert_eq!(world.change(done), Ok(()), "and now it is");
}

fn undecided(terms: Terms) -> Proposal {
    Proposal {
        owner: ACME,
        terms,
        source: Source::Policy,
        targets: ["0.0.0.0/1", "198.51.100.0/24"].map(target).to_vec(),
    }
}

/// Nothing protected yet, and something to decide.
#[test]
fn a_tunnel_with_a_review_waiting_is_not_simply_removed() {
    let mut a = Authority::default();
    a.register(ACME, TERMS).unwrap();
    a.propose(Request(1), &undecided(TERMS)).unwrap();
    assert!(a.kept().is_empty());
    assert_eq!(a.remove(ACME), Err(Refused::StillProtecting));
}

#[test]
fn what_it_left_undecided_takes_an_administrator() {
    let mut a = Authority::default();
    a.register(ACME, MANAGED).unwrap();
    a.propose(Request(1), &undecided(MANAGED)).unwrap();
    a.register(ACME, TERMS).unwrap();
    let plan = a.plan_removal(ACME, RELEASE).unwrap();
    assert!(plan.needs_administrator);
}

#[test]
fn a_move_takes_the_review_along() {
    let mut a = Authority::default();
    a.register(ACME, TERMS).unwrap();
    a.register(GLOBEX, TERMS).unwrap();
    a.propose(Request(1), &undecided(TERMS)).unwrap();
    let plan = a.plan_removal(ACME, TO_GLOBEX).unwrap();
    a.remove_as(Request(2), &plan, None).unwrap();
    let review = a.review(GLOBEX, &[target("198.51.100.0/24")]).unwrap();
    a.settle(&review, None).unwrap();
    assert!(!a.may_go_direct(ip("198.51.100.7")));
}

/// GLOBEX's was left out by a person. ACME's never was, and moves to GLOBEX.
#[test]
fn a_move_takes_no_decision_from_the_other_tunnel() {
    let mut a = Authority::default();
    a.register(ACME, TERMS).unwrap();
    a.register(GLOBEX, TERMS).unwrap();
    a.propose(Request(1), &undecided(TERMS)).unwrap();
    let same = Proposal {
        owner: GLOBEX,
        ..undecided(TERMS)
    };
    a.propose(Request(2), &same).unwrap();
    let review = a.review(GLOBEX, &[]).unwrap();
    a.settle(&review, None).unwrap();
    let host = ip("198.51.100.7");
    assert_eq!(a.verdict(host), Verdict::UnderReview, "ACME's");
    let plan = a.plan_removal(ACME, TO_GLOBEX).unwrap();
    a.remove_as(Request(3), &plan, None).unwrap();
    assert_eq!(a.verdict(host), Verdict::UnderReview, "nobody decided it");
}
