//! Taking a tunnel away: what it protects is shown, then released or given
//! to another tunnel, by one confirmation of exactly that.

use std::collections::BTreeSet;

use super::super::span::{Span, pieces};
use super::super::{Refused, Request, Tunnel};
use super::{Approval, Asked, Authority, Claim, Moment, Source, approved};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Choice {
    Release,
    Reassign(Tunnel),
}

/// One piece of what the tunnel protects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct Affected {
    pub span: Span,
    pub sources: BTreeSet<Source>,
    /// Whose it is besides: a release leaves it protected for them.
    pub also: BTreeSet<Tunnel>,
    pub sent_direct: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct Removal {
    made: Moment,
    tunnel: Tunnel,
    choice: Choice,
    pub affected: Vec<Affected>,
    /// Never protected, and still to be decided.
    pub under_review: Vec<Span>,
    pub needs_administrator: bool,
}

impl Authority {
    /// What removing `tunnel` would mean, for the person to see. One whose
    /// removal was cut off can be gone and still protect something.
    pub fn plan_removal(&self, tunnel: Tunnel, choice: Choice) -> Result<Removal, Refused> {
        if self.lost {
            return Err(Refused::Unconfirmed);
        }
        let affected = self.affected(tunnel);
        if affected.is_empty() {
            self.terms(tunnel)?;
        }
        let mut its = self.is_managed(tunnel)
            || self.claims_of(tunnel).any(|c| c.kept.managed)
            || self.held_by(tunnel).any(|h| h.kept.managed);
        if let Choice::Reassign(to) = choice {
            if to == tunnel {
                return Err(Refused::SameTunnel);
            }
            its |= self.terms(to)?.managed;
        }
        Ok(Removal {
            made: self.now,
            tunnel,
            choice,
            affected,
            under_review: self.held_by(tunnel).map(|h| h.kept.span).collect(),
            needs_administrator: its,
        })
    }

    fn affected(&self, tunnel: Tunnel) -> Vec<Affected> {
        let mut spans = self.spans();
        spans.extend(&self.direct);
        let all = pieces(&spans).into_iter().filter_map(|span| {
            let claims = self.book.claims.iter();
            let (own, others): (Vec<&Claim>, Vec<_>) = claims
                .filter(|c| c.kept.span.contains(span))
                .partition(|c| c.kept.owner == tunnel);
            (!own.is_empty()).then(|| Affected {
                span,
                sources: own.iter().flat_map(|c| c.sources.clone()).collect(),
                also: others.iter().map(|c| c.kept.owner).collect(),
                sent_direct: self.direct.iter().any(|d| d.contains(span)),
            })
        });
        all.collect()
    }

    /// The person agreed to exactly this removal.
    pub fn remove_as(
        &mut self,
        request: Request,
        plan: &Removal,
        approval: Option<&Approval<Removal>>,
    ) -> Result<(), Refused> {
        let asked = Asked::Remove(plan.tunnel, plan.choice);
        // One cut off after it was saved left the guard as it was.
        let again = self.done(request, &asked)?;
        if again && self.claims_of(plan.tunnel).next().is_none() {
            return Ok(());
        }
        self.current(plan.made)?;
        approved(plan.needs_administrator, plan, approval)?;
        self.end_permissions(plan.tunnel);
        match plan.choice {
            Choice::Release => {
                self.book.claims.retain(|c| c.kept.owner != plan.tunnel);
                self.book.held.retain(|h| h.kept.owner != plan.tunnel);
            }
            Choice::Reassign(to) => self.give(plan.tunnel, to),
        }
        self.forget_tunnel(plan.tunnel);
        self.book.done.insert(request, asked);
        self.changed();
        Ok(())
    }

    /// Everything of `from`'s becomes `to`'s, as it was: what was ended
    /// stays ended, and what was IT's stays IT's.
    /// What someone left out for `to` wasn't said about `from`'s.
    fn give(&mut self, from: Tunnel, to: Tunnel) {
        let moved: Vec<Span> = self.held_by(from).map(|h| h.kept.span).collect();
        self.waived
            .retain(|w| w.owner != to || !moved.iter().any(|m| m.overlaps(w.span)));
        let claims = self.book.claims.iter_mut().map(|c| &mut c.kept);
        let held = self.book.held.iter_mut().map(|h| &mut h.kept);
        for kept in claims.chain(held).filter(|k| k.owner == from) {
            kept.owner = to;
        }
    }
}
