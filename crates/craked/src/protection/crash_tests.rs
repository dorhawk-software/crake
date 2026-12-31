//! Every change stopped at every step: nothing protected goes direct, and
//! nothing else is blocked.

use super::disk::Disk;
use super::world::{Fault, Step, Stopped, Way, World};
use super::*;

fn faults() -> Vec<Fault> {
    let mut all = Step::ALL.map(Fault::CrashBefore).to_vec();
    for saves in [Step::SaveGuard, Step::SaveLedger] {
        all.extend([Fault::Fails(saves), Fault::Unsure(saves)]);
    }
    all.push(Fault::ReplyLost);
    all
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

/// The world as it is, after craked starts again, and after the computer does.
fn afterwards(world: &World) -> [World; 3] {
    let mut restarted = world.clone();
    restarted.restart();
    [world.clone(), restarted, World::start(world.disk.clone())]
}

#[derive(Debug, Clone, Copy)]
enum Change {
    Off,
    Forget,
    Learn,
    Profile,
    Remove,
}

impl Change {
    fn apply(self, a: &mut super::ledger::Authority) -> Result<(), Refused> {
        match self {
            Self::Off => a.down(ACME, Instance(1)),
            Self::Forget => a.end(Request(2), ACME, Target::host(HOST), Ended::Forgotten),
            Self::Learn => a.protect(Request(2), ACME, &[Target::host(HOST6)]),
            Self::Profile => a.register(
                ACME,
                Terms {
                    config: Revision(2),
                    ..TERMS
                },
            ),
            Self::Remove => {
                assert_eq!(a.remove(ACME), Err(Refused::StillProtecting));
                a.down(ACME, Instance(1))
            }
        }
    }
}

#[test]
fn no_stopped_change_sends_a_protected_host_direct() {
    let changes = [
        Change::Off,
        Change::Forget,
        Change::Learn,
        Change::Profile,
        Change::Remove,
    ];
    for change in changes {
        for fault in faults() {
            let mut world = acme();
            let stopped = world.change_with(Some(fault), |a| change.apply(a));
            assert!(stopped.is_err(), "{change:?} {fault:?}");
            for (when, after) in afterwards(&world).iter().enumerate() {
                let at = format!("{change:?} {fault:?} {when}");
                assert!(!after.lets(HOST, Way::Direct), "{at}");
                assert!(after.lets(ELSEWHERE, Way::Direct), "{at}");
            }
        }
    }
}

/// An address is handed to the app only after `Ok`; what may be on the disk
/// after a failure stays protected whatever is saved next.
#[test]
fn an_unsure_save_never_loses_what_it_may_have_saved() {
    for fault in faults() {
        let mut world = acme();
        let learn =
            |a: &mut super::ledger::Authority| a.protect(Request(2), ACME, &[Target::host(HOST6)]);
        let stopped = world.change_with(Some(fault), learn).unwrap_err();
        if stopped == Stopped::Crashed {
            world.restart();
            // Its tunnel ended with it.
            world.change(|a| a.up(ACME, TERMS, Instance(2))).unwrap();
        }
        if stopped == Stopped::NotSaved {
            world.change(|_| Ok(())).unwrap();
            for after in afterwards(&world) {
                assert!(!after.lets(HOST6, Way::Direct), "{fault:?}");
            }
        }
        world.change(learn).unwrap();
        for after in afterwards(&world) {
            assert!(!after.lets(HOST6, Way::Direct), "{fault:?}, asked again");
        }
        let up = Instance(if stopped == Stopped::Crashed { 2 } else { 1 });
        assert!(world.lets(HOST6, Way::Through(up)), "{fault:?}");
    }
}

#[test]
fn direct_opens_only_when_the_change_is_complete() {
    for fault in faults() {
        let mut world = acme();
        let offer = world.authority.offer(Target::host(HOST)).unwrap();
        let stopped = world.change_with(Some(fault), |a| a.authorize(&offer));
        let done = stopped == Err(Stopped::NoReply);
        assert_eq!(world.lets(HOST, Way::Direct), done, "{fault:?}");
        let [_, restarted, rebooted] = afterwards(&world);
        for after in [restarted, rebooted] {
            assert!(!after.lets(HOST, Way::Direct), "{fault:?}");
        }
    }
}

#[test]
fn an_old_device_loses_its_permit_before_the_new_one_gets_its() {
    let mut world = acme();
    let next = |a: &mut super::ledger::Authority| a.up(ACME, TERMS, Instance(2));
    let stopped = world.change_with(Some(Fault::CrashBefore(Step::Loosen)), next);
    assert_eq!(stopped, Err(Stopped::Crashed));
    for instance in [1, 2] {
        assert!(!world.lets(HOST, Way::Through(Instance(instance))));
    }
    let mut world = acme();
    world.change(next).unwrap();
    assert!(!world.lets(HOST, Way::Through(Instance(1))));
    assert!(world.lets(HOST, Way::Through(Instance(2))));
}

/// Sent direct as part of a range, then learned: the permission wasn't
/// given for what is protected now, whether the save is sure or not.
#[test]
fn an_unsure_save_ends_a_wider_permission() {
    let inside = ip("192.0.2.77");
    for fault in [
        Fault::Unsure(Step::SaveGuard),
        Fault::Unsure(Step::SaveLedger),
    ] {
        let mut world = acme();
        let offer = world.authority.offer(target("192.0.2.0/24")).unwrap();
        world.change(|a| a.authorize(&offer)).unwrap();
        assert!(world.lets(inside, Way::Direct));
        let learn =
            |a: &mut super::ledger::Authority| a.protect(Request(2), ACME, &[Target::host(inside)]);
        assert_eq!(
            world.change_with(Some(fault), learn),
            Err(Stopped::NotSaved)
        );
        assert!(!world.lets(inside, Way::Direct), "{fault:?}");
        assert!(!world.authority.may_go_direct(inside), "{fault:?}");
    }
}
