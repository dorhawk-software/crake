//! Every name a tunnel's DNS gave one address (issue #38): Crake routes the
//! address, so its row speaks for all of them
//! (design/proposals/names-of-a-learned-host.html, A).

use std::collections::{BTreeMap, BTreeSet};
use std::net::IpAddr;

use crate::added::Name;
use crate::hosts::TunnelHosts;
use crate::units::SECS_PER_DAY;

/// A name not seen for this long is left out: its address may be another
/// host's by now.
const SEEN_WITHIN: u64 = 30 * SECS_PER_DAY;

/// What its DNS called each address, in its own domains.
pub struct SeenNames(BTreeMap<IpAddr, BTreeSet<Name>>);

/// An address's names: the one its row leads with, and the rest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names {
    // practices-allow types: the name as the host store keeps it
    pub first: Option<String>,
    pub also: Vec<Name>,
}

impl SeenNames {
    // practices-allow types: seconds since the epoch, as the host store counts
    pub fn of(hosts: &TunnelHosts, now: u64) -> Self {
        let mut seen: BTreeMap<IpAddr, BTreeSet<Name>> = BTreeMap::new();
        for (name, (addrs, at)) in &hosts.answers {
            if now.saturating_sub(*at) > SEEN_WITHIN {
                continue;
            }
            let Some(name) = Name::new(name) else {
                continue;
            };
            for addr in addrs {
                seen.entry(*addr).or_default().insert(name.clone());
            }
        }
        Self(seen)
    }

    /// The name it was learned under leads, whenever that was seen.
    pub fn names(&self, addr: IpAddr, learned_name: Option<&String>) -> Names {
        let seen = self.0.get(&addr).into_iter().flatten();
        let first = learned_name
            .cloned()
            .or_else(|| seen.clone().next().map(Name::to_string));
        let also = seen.filter(|name| Some(name.as_str()) != first.as_deref());
        Names {
            also: also.cloned().collect(),
            first,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 100 * SECS_PER_DAY;

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    /// `git`, `code` and `registry` at one address; `old` was, long ago.
    fn hosts(addr: IpAddr) -> TunnelHosts {
        let mut hosts = TunnelHosts::default();
        hosts.remember("registry.acme.internal", &[addr], NOW);
        hosts.remember("git.acme.internal", &[addr], NOW);
        hosts.remember("code.acme.internal", &[addr], NOW);
        hosts.remember("old.acme.internal", &[addr], NOW - SEEN_WITHIN - 1);
        hosts
    }

    #[test]
    fn the_name_it_was_learned_under_leads_the_rest() {
        let addr = "10.40.3.21".parse().unwrap();
        let seen = SeenNames::of(&hosts(addr), NOW);
        let git = "git.acme.internal".to_owned();
        let names = seen.names(addr, Some(&git));
        assert_eq!(names.first, Some(git));
        let also = [name("code.acme.internal"), name("registry.acme.internal")];
        assert_eq!(names.also, also);
    }

    #[test]
    fn a_host_found_by_its_connection_has_the_names_seen_since() {
        let addr = "10.40.3.21".parse().unwrap();
        let seen = SeenNames::of(&hosts(addr), NOW);
        let names = seen.names(addr, None);
        assert_eq!(names.first.as_deref(), Some("code.acme.internal"));
        let other = seen.names("10.62.0.18".parse().unwrap(), None);
        assert_eq!(other, Names::default());
    }
}
