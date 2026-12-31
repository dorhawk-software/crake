//! What a person, or a gateway's policy, asks to protect, and what waits for
//! a decision because it is too much.

use super::super::breadth::{LeftOut, Sorted, unfit};
use super::super::disk::Kept;
use super::super::span::Span;
use super::super::{Refused, Request, Terms, Tunnel};
use super::{Approval, Asked, Authority, Moment, Source, approved};
use crate::hosts::Target;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct Proposal {
    pub owner: Tunnel,
    /// The tunnel's, when this was read from it.
    pub terms: Terms,
    pub source: Source,
    pub targets: Vec<Target>,
}

/// Proposed, not protected, and not decided by anyone yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Held {
    pub kept: Kept,
    source: Source,
}

/// A decision about a tunnel's held networks, for the person to see: what
/// would be protected and what wouldn't.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct Review {
    made: Moment,
    owner: Tunnel,
    protect: Vec<Held>,
    pub unprotected: Vec<Span>,
    needs_administrator: bool,
}

impl Authority {
    /// Protect what is clear, hold what is too much, and say what can't be.
    pub fn propose(&mut self, request: Request, proposal: &Proposal) -> Result<(), Refused> {
        let asked = Asked::Propose(proposal.clone());
        if self.done(request, &asked)? {
            return Ok(());
        }
        let owner = proposal.owner;
        let terms = *self.terms(owner)?;
        if terms != proposal.terms {
            return Err(Refused::Stale);
        }
        if proposal.source == Source::Hint {
            let hints = self.book.hints.entry(owner).or_default();
            hints.clone_from(&proposal.targets);
        } else {
            let mut sorted = Sorted::of(&proposal.targets);
            sorted.spans = self.free(proposal, &sorted)?;
            self.take(proposal, &sorted, terms.managed);
        }
        self.book.done.insert(request, asked);
        self.changed();
        Ok(())
    }

    /// The parts that aren't another tunnel's. A person's request with any
    /// that are is refused whole; a policy is protected around them.
    fn free(&self, proposal: &Proposal, sorted: &Sorted) -> Result<Vec<Span>, Refused> {
        let others = self.others(proposal.owner);
        if proposal.source == Source::Policy {
            let free = sorted.spans.iter().flat_map(|s| s.without(&others));
            return Ok(free.collect());
        }
        if !sorted.left_out.is_empty() {
            return Err(Refused::Unroutable);
        }
        if others
            .iter()
            .any(|o| sorted.spans.iter().any(|s| s.overlaps(*o)))
        {
            return Err(Refused::Contested);
        }
        Ok(sorted.spans.clone())
    }

    fn take(&mut self, proposal: &Proposal, sorted: &Sorted, managed: bool) {
        let owner = proposal.owner;
        let source = proposal.source;
        let doubtful = sorted.doubtful(&self.spans());
        for span in &sorted.spans {
            let kept = Kept {
                span: *span,
                owner,
                managed,
            };
            if !doubtful.contains(span) {
                self.claim(kept, source);
                self.book
                    .held
                    .retain(|h| h.kept.owner != owner || !span.contains(h.kept.span));
                continue;
            }
            // Only what nobody was asked about yet.
            let mut known: Vec<Span> = self.held_by(owner).map(|h| h.kept.span).collect();
            known.extend(self.claims_of(owner).map(|c| c.kept.span));
            let new = span.without(&known).into_iter().map(|span| Held {
                kept: Kept { span, ..kept },
                source,
            });
            self.book.held.extend(new);
        }
        if source == Source::Policy {
            self.book.left_out.insert(owner, sorted.left_out.clone());
        }
    }

    pub(super) fn held_by(&self, owner: Tunnel) -> impl Iterator<Item = &Held> {
        let all = self.book.held.iter();
        all.filter(move |h| h.kept.owner == owner)
    }

    /// Whether `span` waits for a decision. One to leave it out is good
    /// until the next start, as every permission is.
    pub(super) fn is_held(&self, span: Span) -> bool {
        self.book.held.iter().any(|h| {
            let mut left_out = self.waived.iter().filter(|w| w.owner == h.kept.owner);
            h.kept.span.contains(span) && !left_out.any(|w| w.span.contains(span))
        })
    }

    /// Something has yet to be decided, if only after the next start.
    pub fn is_waiting(&self) -> bool {
        !self.book.held.is_empty()
    }

    pub fn is_under_review(&self) -> bool {
        self.book.held.iter().any(|h| self.is_held(h.kept.span))
    }

    /// What of `owner`'s policy can't be protected at all.
    pub fn left_out(&self, owner: Tunnel) -> &[LeftOut] {
        self.book.left_out.get(&owner).map_or(&[], Vec::as_slice)
    }

    /// Networks `owner`'s gateway only mentioned: not protected, not routed.
    pub fn hints(&self, owner: Tunnel) -> &[Target] {
        self.book.hints.get(&owner).map_or(&[], Vec::as_slice)
    }

    /// What protecting `keep` of the held networks would leave unprotected.
    pub fn review(&self, owner: Tunnel, keep: &[Target]) -> Result<Review, Refused> {
        if self.lost {
            return Err(Refused::Unconfirmed);
        }
        let held: Vec<Held> = self.held_by(owner).copied().collect();
        if held.is_empty() {
            return Err(Refused::NotProtected);
        }
        let mut protect = Vec::new();
        for target in keep {
            let span = Span::of(*target)?;
            let within = held.iter().find(|h| h.kept.span.contains(span));
            let mut one = *within.ok_or(Refused::NotProtected)?;
            one.kept.span = span;
            protect.push(one);
        }
        let kept: Vec<Span> = protect.iter().map(|h| h.kept.span).collect();
        if !unfit(&self.spans(), &kept).is_empty() {
            return Err(Refused::TooMuch);
        }
        let rest = held.iter().flat_map(|h| h.kept.span.without(&kept));
        let unprotected: Vec<Span> = rest.collect();
        let its = self.is_managed(owner) || held.iter().any(|h| h.kept.managed);
        Ok(Review {
            made: self.now,
            owner,
            protect,
            needs_administrator: its && !unprotected.is_empty(),
            unprotected,
        })
    }

    /// The person agreed to exactly this review.
    pub fn settle(
        &mut self,
        review: &Review,
        approval: Option<&Approval<Review>>,
    ) -> Result<(), Refused> {
        self.current(review.made)?;
        approved(review.needs_administrator, review, approval)?;
        let held: Vec<Held> = self.held_by(review.owner).copied().collect();
        self.book.held.retain(|h| h.kept.owner != review.owner);
        for span in &review.unprotected {
            let whole = held.iter().find(|h| h.kept.span.contains(*span));
            let mut rest = *whole.expect("a review leaves out only what was held");
            rest.kept.span = *span;
            self.book.held.push(rest);
            self.waived.push(rest.kept);
        }
        let others = self.others(review.owner);
        for one in &review.protect {
            for span in one.kept.span.without(&others) {
                self.claim(Kept { span, ..one.kept }, one.source);
            }
        }
        self.changed();
        Ok(())
    }
}
