//! A change carried out: tighten, record, loosen, in that order, with a
//! stand-in for the system's filter that a test can stop anywhere.

use std::net::IpAddr;

use super::disk::{Disk, Kept, Read};
use super::ledger::{Authority, Decided, Function};
use super::span::Span;
use super::{Instance, Refused, Verdict};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Way {
    Direct,
    Through(Instance),
    /// The local router's own work: neighbours, DHCP.
    Gateway,
    /// A public name asked of the local network's DNS, by Crake.
    Lookup,
}

/// What can be said about the protection, from what was seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Assurance {
    /// Everything recorded is blocked but for what is meant, and saved.
    Confirmed,
    /// Blocked now; one of the two records doesn't have all of it.
    NotAllSaved,
    /// So is everything decided; something still isn't.
    UnderReview,
    /// So is everything known, and there may be more.
    RestUnknown,
    /// The filter lets through what it shouldn't.
    Gap,
    NothingProtected,
    /// Nobody can tell.
    Unconfirmed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    SaveGuard,
    Tighten,
    SaveLedger,
    /// The guard lets go only of what the ledger has let go of.
    TrimGuard,
    Loosen,
}

impl Step {
    pub const ALL: [Self; 5] = [
        Self::SaveGuard,
        Self::Tighten,
        Self::SaveLedger,
        Self::TrimGuard,
        Self::Loosen,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fault {
    CrashBefore(Step),
    /// Nothing was written.
    Fails(Step),
    /// It may have been written: the disk didn't confirm it.
    Unsure(Step),
    /// Done, and the caller never heard.
    ReplyLost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Stopped {
    Refused(Refused),
    Crashed,
    NotSaved,
    NoReply,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Permit {
    span: Span,
    way: Way,
}

/// The system's filter: what it denies, but for these permits.
#[derive(Debug, Clone, Default)]
struct Filter {
    denied: Vec<Kept>,
    permits: Vec<Permit>,
}

fn permits(authority: &Authority) -> Vec<Permit> {
    let local = authority.allowed_locally().into_iter().map(|a| Permit {
        span: Span::host(a.addr),
        way: match a.function {
            Function::Gateway => Way::Gateway,
            Function::Lookup => Way::Lookup,
        },
    });
    let all = authority.effective().into_iter();
    all.filter_map(|Decided { span, verdict }| match verdict {
        Verdict::Through(i) => Some(Permit {
            span,
            way: Way::Through(i),
        }),
        Verdict::Direct => Some(Permit {
            span,
            way: Way::Direct,
        }),
        _ => None,
    })
    .chain(local)
    .collect()
}

impl Filter {
    /// Deny more, and take back every permit that isn't meant any more.
    fn tighten(&mut self, authority: &Authority) {
        self.deny(authority);
        let before = std::mem::take(&mut self.permits);
        self.permits = permits(authority);
        self.permits.retain(|p| {
            before
                .iter()
                .any(|b| b.way == p.way && b.span.contains(p.span))
        });
    }

    fn deny(&mut self, authority: &Authority) {
        for kept in authority.kept() {
            if !self.denied.contains(&kept) {
                self.denied.push(kept);
            }
        }
    }

    /// Nobody knows what is meant: what is blocked stays blocked, and a
    /// tunnel seen running keeps its way. No other permit is kept.
    fn hold(&mut self, authority: &Authority, running: &[Instance]) {
        self.deny(authority);
        self.permits
            .retain(|p| matches!(p.way, Way::Through(i) if running.contains(&i)));
    }

    /// Whether it blocks all that `authority` wants blocked, but for what it
    /// allows.
    fn enforces(&self, authority: &Authority) -> bool {
        let meant = permits(authority);
        let kept = authority.kept();
        kept.iter().all(|k| self.denied.contains(k))
            && self.permits.iter().all(|p| meant.contains(p))
    }

    fn lets(&self, addr: IpAddr, way: Way) -> bool {
        let host = Span::host(addr);
        !self.denied.iter().any(|d| d.span.contains(host))
            || self
                .permits
                .iter()
                .any(|p| p.way == way && p.span.contains(host))
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct World {
    pub disk: Disk,
    pub authority: Authority,
    filter: Filter,
    /// What craked read of the disk when it started, said again at every
    /// save: the disk may have been emptied since.
    unknown: bool,
    starts: u64,
    /// The filter can't be read back.
    pub unreadable: bool,
}

impl World {
    /// The computer starts: the filter denies from the disk by itself,
    /// before there is a network or a craked.
    pub fn start(disk: Disk) -> Self {
        let mut world = Self {
            filter: Filter {
                denied: Authority::boot(&disk).kept(),
                permits: Vec::new(),
            },
            disk,
            ..Self::default()
        };
        world.restart();
        world
    }

    /// craked starts again, and its tunnels ended with it; the filter
    /// stayed as it was.
    pub fn restart(&mut self) {
        self.restart_with(&[]);
    }

    /// craked starts again and finds `running` as they were.
    pub fn restart_with(&mut self, running: &[Instance]) {
        self.disk.starts += 1;
        self.starts = self.disk.starts;
        // Only Crake fills the filter: what the disk can't explain, it lost.
        let known = Authority::boot(&self.disk).kept();
        self.disk.initialized |= self.filter.denied.iter().any(|k| !known.contains(k));
        self.authority = Authority::boot_with(&self.disk, &self.filter.denied);
        if !self.authority.is_lost() {
            self.disk.unknown |= self.disk.is_behind();
            self.write_down(&known);
            self.filter.tighten(&self.authority);
            self.unknown = self.disk.unknown;
            return;
        }
        self.disk.unknown = true;
        self.unknown = true;
        let survived = self.authority.kept();
        if !survived.is_empty() {
            self.disk.guard = Read::Known(survived);
        }
        self.filter.hold(&self.authority, running);
    }

    /// What one record alone knew, or the filter, goes into the others: any
    /// of them may be the next to be lost.
    fn write_down(&mut self, known: &[Kept]) {
        let kept = self.authority.kept();
        if let Read::Known(book) = &self.disk.ledger {
            let has = book.kept();
            if kept.iter().any(|k| !has.contains(k)) {
                self.save_ledger(&self.authority.clone());
            }
        }
        if kept.iter().any(|k| !known.contains(k)) {
            self.disk.guard = Read::Known(kept);
        }
    }

    fn save_ledger(&mut self, authority: &Authority) {
        let book = authority.to_save();
        self.disk.mark = Some(book.saved);
        self.disk.ledger = Read::Known(book);
    }

    /// A copy of the records is put back. What was found since stays.
    pub fn restore(&mut self, copy: &Disk) {
        if !copy.ledger.is_known() {
            return;
        }
        let guard = [self.disk.guard.known(), copy.guard.known()].concat();
        self.disk.guard = Read::Known(guard);
        self.disk.ledger = copy.ledger.clone();
        self.disk.unknown = copy.unknown;
        // On an empty disk nothing says how old the copy is.
        self.disk.initialized = true;
        self.disk.starts = self.disk.starts.max(copy.starts);
        self.restart();
    }

    /// Something else emptied the filter.
    pub fn flush(&mut self) {
        self.filter = Filter::default();
    }

    /// Never more than what was read back and saved can show.
    pub fn assurance(&self) -> Assurance {
        let kept = self.authority.kept();
        if self.unreadable || self.authority.is_lost() {
            Assurance::Unconfirmed
        } else if !self.filter.enforces(&self.authority) {
            Assurance::Gap
        } else if self.unknown {
            Assurance::RestUnknown
        } else if self.authority.is_under_review() {
            Assurance::UnderReview
        } else if kept.is_empty() {
            Assurance::NothingProtected
        } else if kept.iter().all(|k| self.is_saved(k)) {
            Assurance::Confirmed
        } else {
            Assurance::NotAllSaved
        }
    }

    fn is_saved(&self, kept: &Kept) -> bool {
        let Read::Known(book) = &self.disk.ledger else {
            return false;
        };
        book.kept().contains(kept) && self.disk.guard.known().contains(kept)
    }

    pub fn lets(&self, addr: IpAddr, way: Way) -> bool {
        self.filter.lets(addr, way)
    }

    pub fn change(
        &mut self,
        change: impl FnOnce(&mut Authority) -> Result<(), Refused>,
    ) -> Result<(), Stopped> {
        self.change_with(None, change)
    }

    pub fn change_with(
        &mut self,
        fault: Option<Fault>,
        change: impl FnOnce(&mut Authority) -> Result<(), Refused>,
    ) -> Result<(), Stopped> {
        let mut next = self.authority.clone();
        change(&mut next).map_err(Stopped::Refused)?;
        // Saving would write over what little is known.
        if next.is_lost() || self.unreadable {
            return Err(Stopped::Refused(Refused::Unconfirmed));
        }
        for step in Step::ALL {
            if fault == Some(Fault::CrashBefore(step)) {
                return Err(Stopped::Crashed);
            }
            if fault == Some(Fault::Fails(step)) {
                return self.not_saved(&next);
            }
            self.run(step, &next);
            if fault == Some(Fault::Unsure(step)) {
                return self.not_saved(&next);
            }
        }
        self.authority = next;
        if fault == Some(Fault::ReplyLost) {
            return Err(Stopped::NoReply);
        }
        Ok(())
    }

    /// The change didn't happen, but what it would have protected may be on
    /// the disk: it stays protected, so no later save takes it off again.
    fn not_saved(&mut self, next: &Authority) -> Result<(), Stopped> {
        self.authority.adopt(&next.kept());
        self.filter.tighten(&self.authority);
        Err(Stopped::NotSaved)
    }

    fn run(&mut self, step: Step, next: &Authority) {
        match step {
            Step::SaveGuard => {
                self.disk.initialized = true;
                self.disk.unknown |= self.unknown;
                self.disk.starts = self.disk.starts.max(self.starts);
                let mut both = self.authority.kept();
                both.extend(next.kept());
                self.disk.guard = Read::Known(both);
                self.disk.waiting |= next.is_waiting();
            }
            Step::Tighten => self.filter.tighten(next),
            Step::SaveLedger => self.save_ledger(next),
            Step::TrimGuard => {
                self.disk.guard = Read::Known(next.kept());
                self.disk.waiting = next.is_waiting();
            }
            Step::Loosen => {
                self.filter.denied = next.kept();
                self.filter.permits = permits(next);
            }
        }
    }
}
