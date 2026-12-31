//! Ranges of addresses, IPv4 written as IPv6 included, cut into pieces that
//! don't overlap.

use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv6Addr};

use super::Refused;
use super::breadth::{Size, WIDEST};
use crate::hosts::{Target, V4_BITS, V6_BITS};

/// `::ffff:0:0/96`: the IPv6 addresses that are IPv4 ones.
const MAPPED: Span = Span {
    first: IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 0, 0xffff, 0, 0)),
    last: IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 0, 0xffff, 0xffff, 0xffff)),
};
const MAPPED_LEN: u8 = V6_BITS - V4_BITS;

/// First and last address, both in it. Every IPv4 address sorts before
/// every IPv6 one, so the two never overlap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Span {
    first: IpAddr,
    last: IpAddr,
}

impl Span {
    pub fn host(addr: IpAddr) -> Self {
        Self::raw(Target::host(addr.to_canonical()))
    }

    /// A destination Crake may protect.
    pub fn of(target: Target) -> Result<Self, Refused> {
        let target = canonical(target)?;
        target.check_routable().map_err(|_| Refused::Unroutable)?;
        Ok(Self::raw(target))
    }

    /// `target`'s range, if it is wider than Crake will ever protect: the
    /// default route, or one like it.
    pub fn too_wide(target: Target) -> Option<Self> {
        let span = Self::raw(canonical(target).unwrap_or(target));
        let widest = if span.is_ipv6() { WIDEST.v6 } else { WIDEST.v4 };
        (span.size() > widest).then_some(span)
    }

    pub fn raw(target: Target) -> Self {
        let len = u32::from(target.prefix_len());
        let last = match target.addr() {
            IpAddr::V4(a) => {
                let free = u32::MAX.checked_shr(len).unwrap_or(0);
                IpAddr::V4((u32::from(a) | free).into())
            }
            IpAddr::V6(a) => {
                let free = u128::MAX.checked_shr(len).unwrap_or(0);
                IpAddr::V6((u128::from(a) | free).into())
            }
        };
        Self {
            first: target.addr(),
            last,
        }
    }

    pub fn is_ipv6(self) -> bool {
        self.first.is_ipv6()
    }

    pub fn is_host(self) -> bool {
        self.first == self.last
    }

    /// How many addresses; all of IPv6 counts as one fewer than there are.
    pub fn size(self) -> Size {
        let number = |addr| match addr {
            IpAddr::V4(a) => u128::from(u32::from(a)),
            IpAddr::V6(a) => u128::from(a),
        };
        Size((number(self.last) - number(self.first)).saturating_add(1))
    }

    /// What is left of it around `others`.
    pub fn without(self, others: &[Self]) -> Vec<Self> {
        let others = others.iter().filter(|o| o.overlaps(self)).copied();
        let others: Vec<Self> = others.collect();
        let mut all = others.clone();
        all.push(self);
        let left = pieces(&all).into_iter();
        left.filter(|p| self.contains(*p) && !others.iter().any(|o| o.overlaps(*p)))
            .collect()
    }

    pub fn contains(self, other: Self) -> bool {
        self.first <= other.first && other.last <= self.last
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.first <= other.last && other.first <= self.last
    }
}

/// An IPv4 destination written as IPv6 is the IPv4 one. A wider IPv6 range
/// around all of them can't be written as either: refused.
fn canonical(target: Target) -> Result<Target, Refused> {
    let span = Span::raw(target);
    if !span.overlaps(MAPPED) {
        return Ok(target);
    }
    if !MAPPED.contains(span) {
        return Err(Refused::Unroutable);
    }
    format!(
        "{}/{}",
        target.addr().to_canonical(),
        target.prefix_len() - MAPPED_LEN
    )
    .parse()
    .map_err(|_| Refused::Unroutable)
}

fn after(addr: IpAddr) -> Option<IpAddr> {
    Some(match addr {
        IpAddr::V4(a) => IpAddr::V4(u32::from(a).checked_add(1)?.into()),
        IpAddr::V6(a) => IpAddr::V6(u128::from(a).checked_add(1)?.into()),
    })
}

fn before(addr: IpAddr) -> Option<IpAddr> {
    Some(match addr {
        IpAddr::V4(a) => IpAddr::V4(u32::from(a).checked_sub(1)?.into()),
        IpAddr::V6(a) => IpAddr::V6(u128::from(a).checked_sub(1)?.into()),
    })
}

/// The same addresses in pieces, each wholly inside or outside every span.
pub(super) fn pieces(spans: &[Span]) -> BTreeSet<Span> {
    let starts = spans.iter().flat_map(|s| [Some(s.first), after(s.last)]);
    let cuts: BTreeSet<IpAddr> = starts.flatten().collect();
    let mut out = BTreeSet::new();
    for span in spans {
        let mut last = span.last;
        for first in cuts.range(span.first..=span.last).rev() {
            out.insert(Span {
                first: *first,
                last,
            });
            let Some(next) = before(*first) else { break };
            last = next;
        }
    }
    out
}
