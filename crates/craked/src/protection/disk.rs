//! What survives: the ledger, a second list the computer's start can deny
//! from alone, and what a Crake before v0.23 left.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;

use serde::Deserialize;

use super::Tunnel;
use super::breadth::{Sorted, unfit};
use super::ledger::{Book, Moment};
use super::span::Span;
use crate::hosts::{Target, TunnelHosts};

/// A record as it was found. Only `Known` says what is in it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) enum Read<T> {
    #[default]
    Absent,
    Known(T),
    Unreadable,
    Damaged,
}

impl<T> Read<T> {
    pub fn is_known(&self) -> bool {
        matches!(self, Self::Known(_))
    }
}

impl Read<Vec<Kept>> {
    /// What it says, and nothing when it can't be read.
    pub fn known(&self) -> &[Kept] {
        match self {
            Self::Known(kept) => kept,
            _ => &[],
        }
    }
}

/// One protected range and whose it is: enough to deny it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Kept {
    pub span: Span,
    pub owner: Tunnel,
    pub managed: bool,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Disk {
    /// v0.23 has run here: from then on, no record is a lost one.
    pub initialized: bool,
    /// How often craked has started: no two starts share a number.
    pub starts: u64,
    pub guard: Read<Vec<Kept>>,
    pub ledger: Read<Book>,
    pub legacy: Read<Vec<Kept>>,
    /// The networks IT's files name for its tunnels: looked at only when
    /// v0.23's own records are lost.
    pub policy: Read<Vec<Kept>>,
    /// The records were lost once, or an old copy was put back: something
    /// may be missing that nobody can name.
    pub unknown: bool,
    /// Which change the ledger was last saved with, kept beside it: an
    /// older ledger is known by it.
    pub mark: Option<Moment>,
    /// Kept with the guard: the ledger also holds what nobody decided yet.
    pub waiting: bool,
}

impl Disk {
    /// Nothing says what was protected. The guard alone does, until the
    /// records were lost: then only a person's word makes a new ledger.
    pub fn is_lost(&self) -> bool {
        match (&self.ledger, &self.guard) {
            (Read::Known(_), _) => false,
            (_, Read::Known(_)) => self.unknown || self.waiting,
            _ if self.initialized => true,
            _ => matches!(self.legacy, Read::Unreadable | Read::Damaged),
        }
    }

    /// The ledger is older than the last one saved here.
    pub fn is_behind(&self) -> bool {
        let Read::Known(book) = &self.ledger else {
            return false;
        };
        self.mark.is_none_or(|mark| mark.outdates(book.saved))
    }
}

/// The networks IT's file names for `owner`, as far as they are a company's.
pub(super) fn named_by_it(owner: Tunnel, targets: &[Target]) -> Vec<Kept> {
    let sorted = Sorted::of(targets);
    let doubtful = sorted.doubtful(&[]);
    let clear = sorted.spans.iter().filter(|s| !doubtful.contains(s));
    let kept = clear.map(|span| Kept {
        span: *span,
        owner,
        managed: true,
    });
    kept.collect()
}

/// How an older Crake's hosts file calls a tunnel.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub(super) struct Name(String);

/// hosts.json, read without changing it, and without calling a file that
/// can't be read or was set aside an empty one (`HostStore::load` does).
pub(super) fn read_hosts(path: &Path) -> Read<BTreeMap<Name, TunnelHosts>> {
    match std::fs::read(path) {
        Ok(text) => serde_json::from_slice(&text).map_or(Read::Damaged, Read::Known),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            let aside = ["damaged", "tmp"].map(|x| path.with_extension(x));
            // One that can't be looked for counts as there.
            if aside.iter().any(|p| p.try_exists().unwrap_or(true)) {
                Read::Damaged
            } else {
                Read::Absent
            }
        }
        Err(_) => Read::Unreadable,
    }
}

/// What an older Crake's hosts leave to protect, and what of it can't be.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Migrated {
    pub kept: Vec<Kept>,
    pub refused: Vec<Target>,
    /// Fine alone and too much together: to be proposed, so that a person
    /// decides.
    pub too_much: Vec<Kept>,
}

impl Migrated {
    /// Once every tunnel's hosts are in it.
    pub fn within_limit(mut self) -> Self {
        let spans: Vec<Span> = self.kept.iter().map(|k| k.span).collect();
        let over = unfit(&[], &spans);
        let all = std::mem::take(&mut self.kept).into_iter();
        (self.too_much, self.kept) = all.partition(|k| over.contains(&k.span));
        self
    }

    /// Everything it knew of the tunnel's, however long ago: expired hosts,
    /// addresses its DNS gave, and those sent direct with Undo too (that
    /// wasn't a choice made knowing what it is now).
    pub fn take(&mut self, owner: Tunnel, managed: bool, hosts: &TunnelHosts) {
        let addrs = hosts
            .learned
            .keys()
            .chain(&hosts.direct)
            .chain(hosts.names.keys())
            .chain(hosts.added.iter().flat_map(|a| &a.addrs))
            .chain(hosts.answers.values().flat_map(|(addrs, _)| addrs));
        let all = addrs.map(|a| Target::host(*a)).chain(hosts.pinned.clone());
        for target in all {
            let Ok(span) = Span::of(target) else {
                self.refused.push(target);
                continue;
            };
            let kept = Kept {
                span,
                owner,
                managed,
            };
            if !self.kept.contains(&kept) {
                self.kept.push(kept);
            }
        }
    }
}
