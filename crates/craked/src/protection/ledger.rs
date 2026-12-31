//! Who a destination belongs to, and where it may go now.

mod local;
mod propose;
mod recovery;
mod removal;

use std::collections::{BTreeMap, BTreeSet};
use std::net::IpAddr;
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) use local::{Conflict, Function, Network, NetworkId, Question, Sight, Unclear};
pub(super) use propose::Proposal;
pub(super) use removal::{Choice, Removal};

use propose::Held;

use super::breadth::{LeftOut, unfit};
use super::disk::{Disk, Kept, Read};
use super::span::{Span, pieces};
use super::{Ended, Instance, Refused, Request, Terms, Tunnel, Verdict, Why};
use crate::hosts::Target;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Routing {
    Wanted,
    Ended(Ended),
}

/// Who asked for a destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Source {
    Learned,
    Added,
    Pinned,
    /// The gateway's trusted policy: protected, whichever kind of tunnel.
    Policy,
    /// A route the gateway only mentioned: neither protected nor routed.
    Hint,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Claim {
    kept: Kept,
    /// None for one found on disk alone.
    sources: BTreeSet<Source>,
    routing: Routing,
}

/// A change as it was asked, to know it again.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Asked {
    Protect(Tunnel, Vec<Span>),
    End(Tunnel, Span, Ended),
    Propose(Proposal),
    Remove(Tunnel, Choice),
}

/// What is saved. No permission is: a restart starts with none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Book {
    claims: Vec<Claim>,
    tunnels: BTreeMap<Tunnel, Terms>,
    done: BTreeMap<Request, Asked>,
    held: Vec<Held>,
    left_out: BTreeMap<Tunnel, Vec<LeftOut>>,
    hints: BTreeMap<Tunnel, Vec<Target>>,
    /// The change this was saved with.
    pub saved: Moment,
}

impl Book {
    pub fn kept(&self) -> Vec<Kept> {
        self.claims.iter().map(|c| c.kept).collect()
    }
}

/// One unbroken line of saves. Records made anew are another one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
struct History(u64);

impl History {
    /// Stands in for a random number: no two are the same.
    fn begin() -> Self {
        static LAST: AtomicU64 = AtomicU64::new(0);
        Self(LAST.fetch_add(1, Ordering::Relaxed) + 1)
    }
}

/// Counting begins again when craked does, so the start is part of it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Moment {
    history: History,
    starts: u64,
    changes: u64,
}

impl Moment {
    /// Whether a ledger saved at `saved` may lack something, when the last
    /// one was saved at this.
    pub fn outdates(self, saved: Self) -> bool {
        self.history != saved.history || self > saved
    }
}

/// What the person is shown before sending a destination direct, and gives
/// back when they agree. Good once, and only for the state it was made on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Offer {
    made: Moment,
    span: Span,
    pub owners: BTreeSet<Tunnel>,
}

/// An administrator agreed to exactly `of`, on the state it was made on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Approval<T> {
    of: T,
}

impl<T: Clone> Approval<T> {
    /// Called only once the system has checked who it is.
    pub fn by_administrator(of: &T) -> Self {
        Self { of: of.clone() }
    }
}

fn approved<T: PartialEq>(
    needed: bool,
    what: &T,
    approval: Option<&Approval<T>>,
) -> Result<(), Refused> {
    match approval {
        Some(approval) if approval.of != *what => Err(Refused::Stale),
        None if needed => Err(Refused::NeedsAdministrator),
        _ => Ok(()),
    }
}

/// One protected piece and where it may go.
#[derive(Debug, Clone, Copy)]
pub(super) struct Decided {
    pub span: Span,
    pub verdict: Verdict,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Authority {
    book: Book,
    lost: bool,
    now: Moment,
    live: BTreeMap<Tunnel, Instance>,
    seen: BTreeSet<Instance>,
    direct: Vec<Span>,
    /// Held networks someone agreed to leave unprotected, since this start.
    waived: Vec<Kept>,
    network: Option<Network>,
    last_network: Option<NetworkId>,
    /// IT's files are there and can't be read.
    its_unread: bool,
}

impl Authority {
    /// From what survived. A record that can't be read is never an empty one.
    pub fn boot(disk: &Disk) -> Self {
        Self::boot_with(disk, &[])
    }

    /// `filter` is what the system's filter, which outlives craked, still
    /// denies: a record too.
    pub fn boot_with(disk: &Disk, filter: &[Kept]) -> Self {
        let mut booted = Self {
            lost: disk.is_lost(),
            now: Moment {
                history: History::begin(),
                starts: disk.starts,
                changes: 0,
            },
            its_unread: matches!(disk.policy, Read::Unreadable | Read::Damaged),
            ..Self::default()
        };
        if let Read::Known(book) = &disk.ledger {
            booted.book = book.clone();
            booted.now.history = book.saved.history;
        }
        booted.adopt(disk.guard.known());
        booted.adopt(filter);
        let own = [disk.ledger.is_known(), disk.guard.is_known()];
        if booted.lost || own == [false, false] {
            booted.adopt(disk.legacy.known());
        }
        if booted.lost {
            booted.adopt(disk.policy.known());
        }
        booted
    }

    pub fn is_lost(&self) -> bool {
        self.lost
    }

    /// Protect what is on disk (or may be) and the book doesn't cover. Whose
    /// it is, the book knows better. What was sent direct before it was
    /// protected isn't any more.
    pub fn adopt(&mut self, kept: &[Kept]) {
        let before = self.kept();
        let covered = |k: &Kept| {
            let mut wider = before.iter().filter(|b| b.span.contains(k.span));
            wider.any(|b| b.managed || !k.managed)
        };
        for kept in kept {
            if !covered(kept) && !self.kept().contains(kept) {
                self.direct.retain(|d| !d.overlaps(kept.span));
                self.book.claims.push(Claim {
                    kept: *kept,
                    sources: BTreeSet::new(),
                    routing: Routing::Ended(Ended::Recovered),
                });
            }
        }
        self.changed();
    }

    fn changed(&mut self) {
        self.now.changes += 1;
    }

    /// Whether `request` was done before, as asked now.
    fn done(&self, request: Request, asked: &Asked) -> Result<bool, Refused> {
        if self.lost {
            return Err(Refused::Unconfirmed);
        }
        match self.book.done.get(&request) {
            None => Ok(false),
            Some(before) if before == asked => Ok(true),
            Some(_) => Err(Refused::RequestReused),
        }
    }

    /// A tunnel, new or with new terms: what it was allowed ends.
    pub fn register(&mut self, tunnel: Tunnel, terms: Terms) -> Result<(), Refused> {
        if self.lost {
            return Err(Refused::Unconfirmed);
        }
        if self.book.tunnels.insert(tunnel, terms) != Some(terms) {
            self.live.remove(&tunnel);
            self.end_permissions(tunnel);
            self.changed();
        }
        Ok(())
    }

    /// Nothing of `tunnel`'s goes direct, or stays out, on an earlier word.
    fn end_permissions(&mut self, tunnel: Tunnel) {
        let own: Vec<Span> = self.claims_of(tunnel).map(|c| c.kept.span).collect();
        self.direct.retain(|d| !own.iter().any(|s| s.overlaps(*d)));
        self.waived.retain(|w| w.owner != tunnel);
    }

    fn claims_of(&self, tunnel: Tunnel) -> impl Iterator<Item = &Claim> {
        let all = self.book.claims.iter();
        all.filter(move |c| c.kept.owner == tunnel)
    }

    fn spans(&self) -> Vec<Span> {
        self.book.claims.iter().map(|c| c.kept.span).collect()
    }

    /// What is any other tunnel's than `owner`'s.
    fn others(&self, owner: Tunnel) -> Vec<Span> {
        let all = self.book.claims.iter().filter(|c| c.kept.owner != owner);
        all.map(|c| c.kept.span).collect()
    }

    fn terms(&self, tunnel: Tunnel) -> Result<&Terms, Refused> {
        let terms = self.book.tunnels.get(&tunnel);
        terms.ok_or(Refused::UnknownTunnel)
    }

    fn is_managed(&self, tunnel: Tunnel) -> bool {
        self.terms(tunnel).is_ok_and(|t| t.managed)
    }

    /// Whether something shown at `made` still is what it showed.
    fn current(&self, made: Moment) -> Result<(), Refused> {
        if self.lost {
            return Err(Refused::Unconfirmed);
        }
        if made != self.now {
            return Err(Refused::Stale);
        }
        Ok(())
    }

    /// `kept` is the tunnel's. A policy says the same at every connection,
    /// so its word on what is known already undoes nothing.
    fn claim(&mut self, kept: Kept, source: Source) {
        let known = self.book.claims.iter().position(|c| c.kept == kept);
        let again = source == Source::Policy && known.is_some();
        let mut claim = match known {
            Some(at) => self.book.claims.remove(at),
            None => Claim {
                kept,
                sources: BTreeSet::new(),
                routing: Routing::Wanted,
            },
        };
        if !again || claim.routing == Routing::Ended(Ended::Recovered) {
            claim.routing = Routing::Wanted;
        }
        if !again {
            self.direct.retain(|d| !d.overlaps(kept.span));
        }
        claim.sources.insert(source);
        self.book.claims.push(claim);
    }

    /// Everything in `targets` becomes the tunnel's, or none of it.
    pub fn protect(
        &mut self,
        request: Request,
        owner: Tunnel,
        targets: &[Target],
    ) -> Result<(), Refused> {
        let spans = targets
            .iter()
            .map(|t| Span::of(*t))
            .collect::<Result<Vec<_>, _>>()?;
        let asked = Asked::Protect(owner, spans.clone());
        if self.done(request, &asked)? {
            return Ok(());
        }
        let managed = self.terms(owner)?.managed;
        let mut others = self.others(owner).into_iter();
        if others.any(|o| spans.iter().any(|s| s.overlaps(o))) {
            return Err(Refused::Contested);
        }
        if !unfit(&self.spans(), &spans).is_empty() {
            return Err(Refused::TooMuch);
        }
        for span in spans {
            let kept = Kept {
                span,
                owner,
                managed,
            };
            self.claim(kept, Source::Learned);
        }
        self.book.done.insert(request, asked);
        self.changed();
        Ok(())
    }

    /// Stop routing it. It stays protected.
    pub fn end(
        &mut self,
        request: Request,
        owner: Tunnel,
        target: Target,
        why: Ended,
    ) -> Result<(), Refused> {
        let span = Span::of(target)?;
        let asked = Asked::End(owner, span, why);
        if self.done(request, &asked)? {
            return Ok(());
        }
        let mut found = false;
        for claim in &mut self.book.claims {
            if claim.kept.owner == owner && claim.kept.span == span {
                claim.routing = Routing::Ended(why);
                found = true;
            }
        }
        if !found {
            return Err(Refused::NotProtected);
        }
        self.book.done.insert(request, asked);
        self.changed();
        Ok(())
    }

    /// The tunnel is up as `instance`, run with `terms`.
    pub fn up(&mut self, tunnel: Tunnel, terms: Terms, instance: Instance) -> Result<(), Refused> {
        if self.lost {
            return Err(Refused::Unconfirmed);
        }
        if *self.terms(tunnel)? != terms || !self.seen.insert(instance) {
            return Err(Refused::Stale);
        }
        self.live.insert(tunnel, instance);
        self.changed();
        Ok(())
    }

    /// `instance` ended, however it did. A late word about an earlier one
    /// says nothing about the one that is up.
    pub fn down(&mut self, tunnel: Tunnel, instance: Instance) -> Result<(), Refused> {
        if self.lost {
            return Err(Refused::Unconfirmed);
        }
        if self.live.get(&tunnel) != Some(&instance) {
            return Err(Refused::Stale);
        }
        self.live.remove(&tunnel);
        self.changed();
        Ok(())
    }

    /// What sending `target` direct would mean, for the person to see.
    pub fn offer(&self, target: Target) -> Result<Offer, Refused> {
        if self.lost {
            return Err(Refused::Unconfirmed);
        }
        let span = Span::of(target)?;
        let mut owners = BTreeSet::new();
        for claim in self.book.claims.iter().map(|c| c.kept) {
            if !claim.span.overlaps(span) {
                continue;
            }
            let now = self.book.tunnels.get(&claim.owner);
            if claim.managed || now.is_some_and(|t| t.managed) {
                return Err(Refused::Managed);
            }
            owners.insert(claim.owner);
        }
        if owners.is_empty() {
            return Err(Refused::NotProtected);
        }
        Ok(Offer {
            made: self.now,
            span,
            owners,
        })
    }

    /// The person agreed to exactly this offer.
    pub fn authorize(&mut self, offer: &Offer) -> Result<(), Refused> {
        self.current(offer.made)?;
        self.direct.push(offer.span);
        self.changed();
        Ok(())
    }

    /// Protected again: whatever touches `target` stops going direct.
    pub fn withdraw(&mut self, target: Target) -> Result<(), Refused> {
        if self.lost {
            return Err(Refused::Unconfirmed);
        }
        let span = Span::of(target)?;
        self.direct.retain(|d| !d.overlaps(span));
        self.changed();
        Ok(())
    }

    /// A tunnel is taken away only once nothing is protected for it.
    pub fn remove(&mut self, tunnel: Tunnel) -> Result<(), Refused> {
        if self.lost {
            return Err(Refused::Unconfirmed);
        }
        let held = self.held_by(tunnel).next().is_some();
        if held || self.claims_of(tunnel).next().is_some() {
            return Err(Refused::StillProtecting);
        }
        if self.is_managed(tunnel) {
            return Err(Refused::NeedsAdministrator);
        }
        self.forget_tunnel(tunnel);
        self.changed();
        Ok(())
    }

    fn forget_tunnel(&mut self, tunnel: Tunnel) {
        self.book.tunnels.remove(&tunnel);
        self.book.left_out.remove(&tunnel);
        self.book.hints.remove(&tunnel);
        self.live.remove(&tunnel);
    }

    pub fn verdict(&self, addr: IpAddr) -> Verdict {
        self.decide(Span::host(addr))
    }

    /// `span` lies wholly inside or outside every claim and permission.
    fn decide(&self, span: Span) -> Verdict {
        if self.lost {
            return Verdict::Unconfirmed;
        }
        let claims = self.book.claims.iter();
        let here: Vec<&Claim> = claims.filter(|c| c.kept.span.contains(span)).collect();
        let Some(one) = here.first() else {
            return if self.is_held(span) {
                Verdict::UnderReview
            } else {
                Verdict::Unprotected
            };
        };
        if self.direct.iter().any(|d| d.contains(span)) {
            return Verdict::Direct;
        }
        if here.iter().any(|c| c.kept.owner != one.kept.owner) {
            return Verdict::Denied(Why::Contested);
        }
        if here.iter().all(|c| c.routing != Routing::Wanted) {
            return Verdict::Denied(Why::Ended);
        }
        if !here.iter().any(|c| self.is_routed(c)) {
            return Verdict::Denied(Why::NotLearned);
        }
        match self.live.get(&one.kept.owner) {
            Some(instance) => Verdict::Through(*instance),
            None => Verdict::Denied(Why::TunnelNotUp),
        }
    }

    /// A split tunnel isn't given what only its policy named.
    fn is_routed(&self, claim: &Claim) -> bool {
        let full = self.terms(claim.kept.owner).is_ok_and(|t| t.full);
        let asked = claim.sources.iter().any(|s| *s != Source::Policy);
        claim.routing == Routing::Wanted && (full || asked)
    }

    /// The tunnel a protected address may be tried through, to learn it. No
    /// other tunnel, and never the direct way.
    pub fn may_try(&self, addr: IpAddr) -> Option<Instance> {
        if !matches!(
            self.verdict(addr),
            Verdict::Denied(Why::Ended | Why::NotLearned)
        ) {
            return None;
        }
        let host = Span::host(addr);
        let mut here = self.book.claims.iter();
        let one = here.find(|c| c.kept.span.contains(host))?;
        self.live.get(&one.kept.owner).copied()
    }

    /// Whether anything of Crake's own (a probe, a recheck, a held first
    /// packet, a retry) may use the direct way. No sender is an exception.
    pub fn may_go_direct(&self, addr: IpAddr) -> bool {
        matches!(self.verdict(addr), Verdict::Unprotected | Verdict::Direct)
    }

    /// Whether a tunnel's DNS answer may reach the app: every address in it,
    /// IPv4 and IPv6, is one the filter already knows about.
    pub fn may_release(&self, addrs: &[IpAddr]) -> bool {
        addrs.iter().all(|a| {
            !matches!(
                self.verdict(*a),
                Verdict::Unprotected | Verdict::UnderReview | Verdict::Unconfirmed
            )
        })
    }

    /// Every protected piece and where it may go.
    pub fn effective(&self) -> Vec<Decided> {
        let mut spans = self.spans();
        spans.extend(&self.direct);
        let decided = pieces(&spans).into_iter().map(|span| Decided {
            span,
            verdict: self.decide(span),
        });
        decided
            .filter(|d| !matches!(d.verdict, Verdict::Unprotected | Verdict::UnderReview))
            .collect()
    }

    /// What the computer's start needs to deny, without the rest.
    pub fn kept(&self) -> Vec<Kept> {
        self.book.kept()
    }

    pub fn to_save(&self) -> Book {
        Book {
            saved: self.now,
            ..self.book.clone()
        }
    }
}
