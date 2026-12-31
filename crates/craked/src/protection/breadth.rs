//! How much of the internet the protected ranges take up together. A tunnel
//! that is off blocks them all, so they may not add up to the machine.

use super::span::{Span, pieces};
use super::target;
use crate::hosts::{Target, V4_BITS, V6_BITS};

/// Provisional (the owner, 2026-12-26): this many times the widest range,
/// for each address family.
const TIMES_WIDEST: u128 = 4;

/// How many addresses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Size(pub u128);

/// Public addresses, each counted once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Taken {
    pub v4: Size,
    pub v6: Size,
}

/// A /8 and a /16: what craked refuses to route anything wider than.
pub(super) const WIDEST: Taken = Taken {
    v4: Size(1 << (V4_BITS - 8)),
    v6: Size(1 << (V6_BITS - 16)),
};

/// What nobody reaches the internet by.
fn private() -> [Span; 5] {
    [
        "10.0.0.0/8",
        "100.64.0.0/10",
        "172.16.0.0/12",
        "192.168.0.0/16",
        "fc00::/7",
    ]
    .map(|s| Span::raw(target(s)))
}

impl Taken {
    pub fn by(spans: &[Span]) -> Self {
        let private = private();
        let mut all = spans.to_vec();
        all.extend(private);
        let mut taken = Self::default();
        for piece in pieces(&all) {
            if private.iter().any(|p| p.contains(piece)) {
                continue;
            }
            let count = if piece.is_ipv6() {
                &mut taken.v6
            } else {
                &mut taken.v4
            };
            count.0 += piece.size().0;
        }
        taken
    }

    fn past_limit(self, ipv6: bool) -> bool {
        if ipv6 {
            self.v6.0 > TIMES_WIDEST * WIDEST.v6.0
        } else {
            self.v4.0 > TIMES_WIDEST * WIDEST.v4.0
        }
    }
}

/// The networks in `wanted` that take more than there is room for beside
/// `have`. All of a family's, not a choice among them. A host always fits.
pub(super) fn unfit(have: &[Span], wanted: &[Span]) -> Vec<Span> {
    let networks = |s: &[Span]| -> Vec<Span> {
        let all = s.iter().filter(|s| !s.is_host());
        all.copied().collect()
    };
    let (have, mut wanted) = (networks(have), networks(wanted));
    let with = |more: &[Span]| Taken::by(&[&have, more].concat());
    let after = with(&wanted);
    let before = with(&[]);
    wanted.retain(|s| after.past_limit(s.is_ipv6()) && with(&[*s]) != before);
    wanted
}

/// Why a range a policy named isn't protected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NotTaken {
    /// The default route, or a range like it.
    TooWide,
    Unroutable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct LeftOut {
    pub target: Target,
    pub why: NotTaken,
}

/// A list as it was named, sorted into what can be protected and what can't.
#[derive(Debug, Default)]
pub(super) struct Sorted {
    pub spans: Vec<Span>,
    wide: Vec<Span>,
    pub left_out: Vec<LeftOut>,
}

impl Sorted {
    pub fn of(targets: &[Target]) -> Self {
        let mut sorted = Self::default();
        for target in targets {
            let why = if let Some(wide) = Span::too_wide(*target) {
                sorted.wide.push(wide);
                NotTaken::TooWide
            } else if let Ok(span) = Span::of(*target) {
                sorted.spans.push(span);
                continue;
            } else {
                NotTaken::Unroutable
            };
            sorted.left_out.push(LeftOut {
                target: *target,
                why,
            });
        }
        sorted
    }

    /// What nobody can call a company's network without asking: public
    /// ranges beside a much wider one, which are the default route's other
    /// pieces as likely as not, and what goes over the limit. One inside
    /// the wide one was named for itself.
    pub fn doubtful(&self, have: &[Span]) -> Vec<Span> {
        let public = |s: Span| Taken::by(&[s]) != Taken::default();
        let beside = |s: Span| {
            let mut wide = self.wide.iter().filter(|w| w.is_ipv6() == s.is_ipv6());
            wide.clone().any(|w| public(*w)) && !wide.any(|w| w.contains(s))
        };
        let (mut doubtful, rest): (Vec<_>, Vec<_>) = self
            .spans
            .iter()
            .partition(|s| !s.is_host() && public(**s) && beside(**s));
        doubtful.extend(unfit(have, &rest));
        doubtful
    }
}
