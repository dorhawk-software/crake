//! Every short story of removals, moves, lost records and recoveries, in
//! which nothing may open that nobody agreed to open.

use super::disk::{Disk, Read};
use super::ledger::{Authority, Choice, Proposal, Removal, Source};
use super::world::{Assurance, Fault, Step, Stopped, Way, World};
use super::*;

const TURNS: usize = 3;
const GLOBEX: Tunnel = Tunnel(2);
const NET: &str = "198.51.100.0/24";
const IN_NET: IpAddr = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 7));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    Policy,
    LearnAgain,
    SendDirect,
    UpAcme,
    UpGlobex,
    Release,
    Move,
    /// With the list shown before the story began.
    ReleaseLate,
    Recover,
    LoseLedger,
    LoseGuard,
    LoseBoth,
    Restart,
    Reboot,
    /// The whole folder, under a running filter.
    Wipe,
    /// A copy made before the story began is put back.
    Restore,
}

const CHANGES: [Event; 9] = [
    Event::Policy,
    Event::LearnAgain,
    Event::SendDirect,
    Event::UpAcme,
    Event::UpGlobex,
    Event::Release,
    Event::Move,
    Event::ReleaseLate,
    Event::Recover,
];
const HAPPENINGS: [Event; 7] = [
    Event::LoseLedger,
    Event::LoseGuard,
    Event::LoseBoth,
    Event::Restart,
    Event::Reboot,
    Event::Wipe,
    Event::Restore,
];
const FAULTS: [Option<Fault>; 6] = [
    None,
    Some(Fault::CrashBefore(Step::SaveLedger)),
    Some(Fault::CrashBefore(Step::TrimGuard)),
    Some(Fault::CrashBefore(Step::Loosen)),
    Some(Fault::Unsure(Step::SaveGuard)),
    Some(Fault::ReplyLost),
];

#[derive(Debug, Clone, Copy)]
struct Turn {
    event: Event,
    fault: Option<Fault>,
}

fn turns() -> Vec<Turn> {
    let with_fault = |event| FAULTS.map(|fault| Turn { event, fault });
    let mut all: Vec<Turn> = CHANGES.into_iter().flat_map(with_fault).collect();
    all.extend(HAPPENINGS.map(|event| Turn { event, fault: None }));
    all
}

/// The world, and what someone who only watched knows.
#[derive(Clone)]
struct Story {
    world: World,
    early: Removal,
    copy: Disk,
    /// The ledger, since the copy was made.
    saved: bool,
    told: Vec<Turn>,
    /// Since the early list was shown.
    changed: bool,
    agreed: bool,
    released: bool,
    moved: bool,
    named: bool,
    acme: Option<Instance>,
    globex: Option<Instance>,
    /// Both records were gone at a start, and at one of the computer's.
    forgot: bool,
    forgot_all: bool,
}

impl Story {
    fn begin() -> Self {
        let mut world = World::start(Disk::default());
        world.change(|a| a.register(ACME, TERMS)).unwrap();
        world.change(|a| a.register(GLOBEX, TERMS)).unwrap();
        world
            .change(|a| a.protect(Request(1), ACME, &[Target::host(HOST)]))
            .unwrap();
        world.change(|a| a.up(ACME, TERMS, Instance(1))).unwrap();
        Self {
            early: world.authority.plan_removal(ACME, Choice::Release).unwrap(),
            copy: world.disk.clone(),
            world,
            saved: false,
            told: Vec::new(),
            changed: false,
            agreed: false,
            released: false,
            moved: false,
            named: false,
            acme: Some(Instance(1)),
            globex: None,
            forgot: false,
            forgot_all: false,
        }
    }

    fn started_again(&mut self, computer: bool) {
        let disk = &self.world.disk;
        let gone = !disk.ledger.is_known() && !disk.guard.is_known();
        self.forgot |= gone;
        self.forgot_all |= gone && computer;
        self.tunnels_ended();
        if computer {
            self.world = World::start(self.world.disk.clone());
        } else {
            self.world.restart();
        }
    }

    fn tunnels_ended(&mut self) {
        self.changed = true;
        self.agreed = false;
        self.acme = None;
        self.globex = None;
    }

    /// The copy has everything only if nothing was saved since.
    fn put_back(&mut self) {
        self.world.restore(&self.copy);
        self.forgot &= self.saved;
        self.tunnels_ended();
    }

    fn take(&mut self, turn: Turn) {
        self.told.push(turn);
        let disk = &mut self.world.disk;
        match turn.event {
            Event::LoseLedger => disk.ledger = Read::Damaged,
            Event::LoseGuard => disk.guard = Read::Damaged,
            Event::LoseBoth => {
                disk.ledger = Read::Damaged;
                disk.guard = Read::Damaged;
            }
            Event::Restart => self.started_again(false),
            Event::Reboot => self.started_again(true),
            Event::Wipe => *disk = Disk::default(),
            Event::Restore => self.put_back(),
            _ => self.change(turn),
        }
    }

    fn change(&mut self, turn: Turn) {
        let number = self.told.len() as u64 + 1;
        let early = self.early.clone();
        let call = |a: &mut Authority| make(a, turn.event, number, &early);
        let end = self.world.change_with(turn.fault, call);
        let late = turn.event == Event::ReleaseLate && self.changed;
        let refused = matches!(end, Err(Stopped::Refused(_)));
        assert!(!late || refused, "an old list was taken: {:?}", self.told);
        let recorded = [Step::TrimGuard, Step::Loosen].map(|s| Some(Fault::CrashBefore(s)));
        match end {
            Ok(()) | Err(Stopped::NoReply) => {
                self.changed = true;
                self.happened(turn.event, Instance(number));
            }
            Err(Stopped::Crashed) => {
                if recorded.contains(&turn.fault) {
                    self.happened(turn.event, Instance(number));
                }
                self.started_again(false);
            }
            Err(Stopped::NotSaved) => self.changed = true,
            Err(Stopped::Refused(_)) => {}
        }
    }

    fn happened(&mut self, event: Event, instance: Instance) {
        self.saved = true;
        match event {
            Event::Policy => self.named = true,
            Event::LearnAgain => self.agreed = false,
            Event::SendDirect => self.agreed = true,
            Event::UpAcme => self.acme = Some(instance),
            Event::UpGlobex => self.globex = Some(instance),
            Event::Release | Event::ReleaseLate => {
                self.released = true;
                self.acme = None;
            }
            Event::Move => {
                self.moved = true;
                self.agreed = false;
                self.acme = None;
            }
            _ => {}
        }
    }

    /// Whether ACME's own may be open: someone released it, or nothing at
    /// all was left to know it by.
    fn may_be_open(&self) -> bool {
        self.released || self.forgot_all
    }

    fn check(&self) {
        let told = &self.told;
        let direct = |addr| self.world.lets(addr, Way::Direct);
        let open = self.may_be_open();
        assert!(direct(ELSEWHERE), "nothing else is blocked: {told:?}");
        assert!(open || self.agreed || !direct(HOST), "opened: {told:?}");
        assert!(open || !self.named || !direct(IN_NET), "opened: {told:?}");
        for number in 1..=self.told.len() as u64 + 1 {
            self.check_tunnel(Instance(number));
        }
        if self.world.assurance() == Assurance::Confirmed {
            self.check_confirmed();
        }
    }

    fn check_tunnel(&self, instance: Instance) {
        let its = Some(instance);
        let meant = self.acme == its || (self.moved && self.globex == its);
        let through = self.world.lets(HOST, Way::Through(instance));
        let told = &self.told;
        assert!(
            !through || meant || self.may_be_open(),
            "through the wrong tunnel: {told:?}"
        );
    }

    fn check_confirmed(&self) {
        let told = &self.told;
        assert!(!self.forgot, "more may be missing: {told:?}");
        let after = World::start(self.world.disk.clone());
        let kept = self.released || !after.lets(HOST, Way::Direct);
        assert!(kept, "gone at the next start: {told:?}");
    }

    fn go_on(&self, turns: &[Turn]) -> usize {
        self.check();
        if self.told.len() == TURNS {
            return 1;
        }
        turns.iter().map(|t| self.after(*t).go_on(turns)).sum()
    }

    fn after(&self, turn: Turn) -> Self {
        let mut next = self.clone();
        next.take(turn);
        next
    }
}

fn make(a: &mut Authority, event: Event, number: u64, early: &Removal) -> Result<(), Refused> {
    let request = Request(number);
    let instance = Instance(number);
    let host = Target::host(HOST);
    match event {
        Event::Policy => a.propose(
            request,
            &Proposal {
                owner: ACME,
                terms: TERMS,
                source: Source::Policy,
                targets: vec![target(NET)],
            },
        ),
        Event::LearnAgain => a.protect(request, ACME, &[host]),
        Event::SendDirect => {
            let offer = a.offer(host)?;
            a.authorize(&offer)
        }
        Event::UpAcme => a.up(ACME, TERMS, instance),
        Event::UpGlobex => a.up(GLOBEX, TERMS, instance),
        Event::Release => {
            let plan = a.plan_removal(ACME, Choice::Release)?;
            a.remove_as(request, &plan, None)
        }
        Event::Move => {
            let plan = a.plan_removal(ACME, Choice::Reassign(GLOBEX))?;
            a.remove_as(request, &plan, None)
        }
        Event::ReleaseLate => a.remove_as(request, early, None),
        Event::Recover => {
            let found = a.recovery()?;
            a.recover(&found, None)
        }
        _ => Ok(()),
    }
}

#[test]
fn no_short_story_opens_what_nobody_released() {
    let turns = turns();
    let begin = Story::begin();
    let stories: usize = std::thread::scope(|scope| {
        let first = turns.iter().map(|t| {
            let next = begin.after(*t);
            let turns = &turns;
            scope.spawn(move || next.go_on(turns))
        });
        let running: Vec<_> = first.collect();
        running.into_iter().map(|r| r.join().unwrap()).sum()
    });
    // Nine changes with each of six faults, and seven happenings.
    assert_eq!(stories, 61 * 61 * 61);
}

/// The same throws every time.
struct Dice(u64);

impl Dice {
    fn one_of(&mut self, turns: &[Turn]) -> Turn {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        turns[usize::try_from(self.0 % turns.len() as u64).unwrap()]
    }
}

/// Longer stories, a sample.
#[test]
fn no_long_story_does_either() {
    const STORIES: usize = 4000;
    const LONG: usize = 14;
    let turns = turns();
    let mut dice = Dice(0x2545_F491_4F6C_DD1D);
    for _ in 0..STORIES {
        let mut story = Story::begin();
        for _ in 0..LONG {
            story.take(dice.one_of(&turns));
            story.check();
        }
    }
}
