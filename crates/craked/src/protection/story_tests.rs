//! Every short story of changes, faults and restarts, checked against a
//! second and simpler account of what was agreed.

use super::disk::Disk;
use super::ledger::{Authority, Offer};
use super::world::{Fault, Step, Stopped, Way, World};
use super::*;

const TURNS: usize = 3;
const NEWER: Terms = Terms {
    config: Revision(2),
    ..TERMS
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    Up,
    Down,
    LearnAnother,
    LearnAgain,
    Forget,
    Profile,
    SendDirect,
    Withdraw,
    Restart,
    Reboot,
}

const EVENTS: [Event; 10] = [
    Event::Up,
    Event::Down,
    Event::LearnAnother,
    Event::LearnAgain,
    Event::Forget,
    Event::Profile,
    Event::SendDirect,
    Event::Withdraw,
    Event::Restart,
    Event::Reboot,
];

const FAULTS: [Option<Fault>; 5] = [
    None,
    Some(Fault::CrashBefore(Step::SaveLedger)),
    Some(Fault::CrashBefore(Step::Loosen)),
    Some(Fault::Unsure(Step::SaveGuard)),
    Some(Fault::ReplyLost),
];

#[derive(Debug, Clone, Copy)]
struct Turn {
    event: Event,
    fault: Option<Fault>,
}

/// One change with what it needs to be asked for.
struct Call {
    event: Event,
    request: Request,
    new: Instance,
    old: Instance,
    offer: Offer,
}

impl Call {
    fn make(&self, a: &mut Authority) -> Result<(), Refused> {
        let host = Target::host(HOST);
        match self.event {
            Event::Up => a
                .up(ACME, TERMS, self.new)
                .or_else(|_| a.up(ACME, NEWER, self.new)),
            Event::Down => a.down(ACME, self.old),
            Event::LearnAnother => a.protect(self.request, ACME, &[Target::host(HOST6)]),
            Event::LearnAgain => a.protect(self.request, ACME, &[host]),
            Event::Forget => a.end(self.request, ACME, host, Ended::Forgotten),
            Event::Profile => a.register(ACME, NEWER),
            Event::SendDirect => a.authorize(&self.offer),
            Event::Withdraw => a.withdraw(host),
            Event::Restart | Event::Reboot => Ok(()),
        }
    }
}

/// The world, and what a person who only watched would expect of it.
#[derive(Clone)]
struct Story {
    world: World,
    told: Vec<Turn>,
    agreed: bool,
    learned: bool,
    up: Option<Instance>,
}

impl Story {
    fn begin() -> Self {
        let mut world = World::start(Disk::default());
        world.change(|a| a.register(ACME, TERMS)).unwrap();
        world
            .change(|a| a.protect(Request(1), ACME, &[Target::host(HOST)]))
            .unwrap();
        world.change(|a| a.up(ACME, TERMS, Instance(1))).unwrap();
        Self {
            world,
            told: Vec::new(),
            agreed: false,
            learned: false,
            up: Some(Instance(1)),
        }
    }

    fn started_again(&mut self) {
        self.agreed = false;
        self.up = None;
    }

    fn take(&mut self, turn: Turn) {
        let new_terms = !self.told.iter().any(|t| t.event == Event::Profile);
        self.told.push(turn);
        match turn.event {
            Event::Restart => self.world.restart(),
            Event::Reboot => self.world = World::start(self.world.disk.clone()),
            _ => return self.change(turn, new_terms),
        }
        self.started_again();
    }

    fn change(&mut self, turn: Turn, new_terms: bool) {
        let number = self.told.len() as u64 + 1;
        let call = Call {
            event: turn.event,
            request: Request(number),
            new: Instance(number),
            old: self.up.unwrap_or(Instance(1)),
            offer: self.world.authority.offer(Target::host(HOST)).unwrap(),
        };
        match self.world.change_with(turn.fault, |a| call.make(a)) {
            Ok(()) | Err(Stopped::NoReply) => self.happened(&call, new_terms),
            Err(Stopped::Crashed) => {
                self.world.restart();
                self.started_again();
            }
            Err(Stopped::NotSaved | Stopped::Refused(_)) => {}
        }
    }

    fn happened(&mut self, call: &Call, new_terms: bool) {
        match call.event {
            Event::Up => self.up = Some(call.new),
            Event::Down => self.up = None,
            Event::LearnAnother => self.learned = true,
            Event::SendDirect => self.agreed = true,
            Event::LearnAgain | Event::Withdraw => self.agreed = false,
            Event::Profile if new_terms => self.started_again(),
            _ => {}
        }
    }

    fn check(&self) {
        let told = &self.told;
        let direct = |addr| self.world.lets(addr, Way::Direct);
        assert!(self.agreed || !direct(HOST), "not agreed: {told:?}");
        assert!(!self.learned || !direct(HOST6), "learned: {told:?}");
        assert!(direct(ELSEWHERE), "nothing else is blocked: {told:?}");
        for number in 1..=TURNS as u64 + 1 {
            let instance = Instance(number);
            if self.up != Some(instance) {
                let old = self.world.lets(HOST, Way::Through(instance));
                assert!(!old, "through a device that's gone: {told:?}");
            }
        }
    }

    /// Every way it can go on. How many stories were told.
    fn go_on(&self) -> usize {
        self.check();
        if self.told.len() == TURNS {
            return 1;
        }
        let mut stories = 0;
        for event in EVENTS {
            let starts = matches!(event, Event::Restart | Event::Reboot);
            let faults = if starts { &FAULTS[..1] } else { &FAULTS[..] };
            for fault in faults {
                let mut next = self.clone();
                next.take(Turn {
                    event,
                    fault: *fault,
                });
                stories += next.go_on();
            }
        }
        stories
    }
}

#[test]
fn no_short_story_sends_a_protected_host_direct() {
    // Eight events with each of five faults, and two starts without any.
    assert_eq!(Story::begin().go_on(), 42 * 42 * 42);
}
