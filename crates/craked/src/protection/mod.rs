//! What must never go direct by itself: the contract for v0.23's
//! protection, as a model. Compiled for tests only: craked doesn't enforce
//! any of it yet.
//!
//! The owner's rules (2026-12-25): everything a tunnel owns is protected;
//! expiry, Forget and Unpin end the routing and keep the protection;
//! direct access needs an explicit, current authorization; protection
//! outlives a crash and a restart of the computer; and nothing blocks the
//! whole machine instead.
//!
//! `ledger` decides, `disk` is what survives, `world` runs a change step by
//! step against a stand-in for the system's filter, so that a test can stop
//! it anywhere.

mod breadth;
mod disk;
mod ledger;
mod span;
mod world;

mod boot_tests;
mod breadth_tests;
mod crash_tests;
mod ledger_tests;
mod local_tests;
mod lost_tests;
mod owner_story_tests;
mod removal_tests;
mod story_tests;

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::hosts::Target;

/// A tunnel for good: never its name, which another may take later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Tunnel(pub u64);

/// One time a tunnel was up. Never its device's name or index: the system
/// gives those to the next device too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Instance(pub u64);

/// The caller's name for one change, to ask again after a lost reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Request(pub u64);

/// Which version of a tunnel's profile or policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Revision(pub u64);

/// What a tunnel ran with: a change of either ends what it was allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Terms {
    pub config: Revision,
    pub policy: Revision,
    /// IT's: the person can't send its destinations direct.
    pub managed: bool,
    /// Everything goes through it; a split tunnel takes only what it is given.
    pub full: bool,
}

/// Why the routing of a destination ended. None of them allows direct.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ended {
    Expired,
    Forgotten,
    Unpinned,
    AnswersDirectly,
    /// Found on disk without the rest of its record.
    Recovered,
}

/// Why a protected destination goes nowhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Why {
    Ended,
    TunnelNotUp,
    /// Named by a split tunnel's policy, and nobody went there yet: tried
    /// through that tunnel only.
    NotLearned,
    /// More than one tunnel's.
    Contested,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// No tunnel's: goes as if Crake weren't there.
    Unprotected,
    Denied(Why),
    Through(Instance),
    /// Protected, and sent direct by the person, now.
    Direct,
    /// Proposed, and over the limit: the person hasn't decided. Crake sends
    /// nothing there itself; the filter can't block it.
    UnderReview,
    /// Every record of what is protected is lost: said, never guessed.
    Unconfirmed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refused {
    /// Loopback, link-local, multicast, or so wide it's most of the machine.
    Unroutable,
    UnknownTunnel,
    /// Another tunnel's already: the whole request is refused.
    Contested,
    NotProtected,
    /// Decided on a state that has changed since, or used before.
    Stale,
    /// The same request with other contents.
    RequestReused,
    Managed,
    StillProtecting,
    /// More of the internet than may be blocked, with what is there already.
    TooMuch,
    /// IT's: an administrator has to agree to exactly this.
    NeedsAdministrator,
    SameTunnel,
    NotLost,
    /// An empty list says nothing about what was protected.
    NothingSurvived,
    /// The records are lost: repaired first.
    Unconfirmed,
}

const ACME: Tunnel = Tunnel(1);
const TERMS: Terms = Terms {
    config: Revision(1),
    policy: Revision(1),
    managed: false,
    full: false,
};
const HOST: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 3));
const HOST6: IpAddr = IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 3));
const ELSEWHERE: IpAddr = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 9));

fn ip(s: &str) -> IpAddr {
    s.parse().unwrap()
}

fn target(s: &str) -> Target {
    s.parse().unwrap()
}
