//! Whether craked's own DNS server may stand in for the system's (macOS:
//! `sys::macos::primary_dns`), and which servers it then asks for public
//! names. Every public name goes through it, so without a server to ask
//! every name would fail: the whole internet, for the user.

use std::collections::BTreeSet;
use std::net::IpAddr;
use std::time::Duration;

use crate::added::Name;

/// The link of craked's own that holds what you listed for tunnels
/// (`manager::listed`): its names come to craked's server always.
pub const LISTED: &str = "crake-listed";

/// Different names in a row the system's servers leave unanswered before
/// craked asks them whether they answer at all. Names, not questions: one
/// lookup asks several (A, AAAA, HTTPS) and asks them again, so until
/// 2026-12-31 a single name with a dead DNS server of its own was enough
/// (issue #31).
const SILENT_NAMES: usize = 3;
/// How long the system keeps its own DNS before craked stands in again.
pub const RETRY: Duration = Duration::from_secs(120);

/// Whether the servers craked asks in the system's stead still answer.
/// When they stop (a captive portal, a network that changed under it),
/// craked steps aside rather than fail every name, and tries again later.
#[derive(Debug, PartialEq, Eq)]
pub enum Watch {
    /// They answer, but for these names since the last answer.
    Answering(BTreeSet<Name>),
    /// Too many without an answer: being asked whether they answer at all.
    Asked,
    /// The system has its DNS back.
    GivenBack,
}

impl Watch {
    pub const fn afresh() -> Self {
        Self::Answering(BTreeSet::new())
    }

    /// The system's servers answered.
    pub fn answered(&mut self) {
        if !matches!(self, Self::GivenBack) {
            *self = Self::afresh();
        }
    }

    /// They left `name` unanswered: true when it's time to ask whether they
    /// answer at all (once).
    pub fn unanswered(&mut self, name: Name) -> bool {
        let Self::Answering(silent) = self else {
            return false;
        };
        silent.insert(name);
        if silent.len() < SILENT_NAMES {
            return false;
        }
        *self = Self::Asked;
        true
    }

    /// Asked, they didn't answer: true when the system gets its DNS back,
    /// false when something was answered meanwhile.
    pub fn silent(&mut self) -> bool {
        let asked = *self == Self::Asked;
        if asked {
            *self = Self::GivenBack;
        }
        asked
    }

    /// craked stands in again (`RETRY` after giving back): counting starts
    /// afresh.
    pub fn retry(&mut self) {
        *self = Self::afresh();
    }
}

/// The servers craked asks for public names in place of the system's: the
/// ones the user typed (they win), or else DHCP's, less craked's own and
/// any it can't ask (a link-local one with its zone, `fe80::1%en0`).
pub fn servers_to_ask(
    typed: Option<&[String]>,
    dhcp: Option<&[String]>,
    own: IpAddr,
) -> Vec<IpAddr> {
    typed
        .filter(|s| !s.is_empty())
        .or(dhcp)
        .unwrap_or_default()
        .iter()
        .filter_map(|s| s.parse().ok())
        .filter(|a| *a != own)
        .collect()
}

/// Whether craked may take the system's DNS servers' place: only while it
/// has one to ask in their stead.
pub fn may_stand_in(typed: Option<&[String]>, dhcp: Option<&[String]>, own: IpAddr) -> bool {
    !servers_to_ask(typed, dhcp, own).is_empty()
}

#[cfg(test)]
mod tests {
    use std::net::{IpAddr, Ipv4Addr};

    use super::*;

    const OWN: IpAddr = IpAddr::V4(Ipv4Addr::new(127, 53, 0, 1));

    fn list(s: &[&str]) -> Vec<String> {
        s.iter().map(|s| (*s).to_owned()).collect()
    }

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    /// Three names in a row unanswered, and nothing when asked: the system
    /// gets its DNS back, once; standing in again, craked counts afresh.
    #[test]
    fn silent_servers_give_the_system_its_dns_back() {
        let mut w = Watch::afresh();
        assert!(!w.unanswered(name("a.example")));
        assert!(!w.unanswered(name("b.example")));
        assert!(w.unanswered(name("c.example")), "three: ask them");
        assert!(!w.unanswered(name("d.example")), "asked once");
        assert!(w.silent());
        assert!(!w.silent(), "given back once");
        assert!(!w.unanswered(name("a.example")));
        w.retry();
        assert_eq!(w, Watch::afresh(), "counting afresh");
    }

    /// Issue #31: a name whose own DNS servers are gone, asked for over
    /// and over (A, AAAA and HTTPS, each again), says nothing about the
    /// network's DNS.
    #[test]
    fn one_dead_name_never_does() {
        let mut w = Watch::afresh();
        for _ in 0..30 {
            assert!(!w.unanswered(name("dead.example")));
        }
    }

    /// An answer to anything, before or while they're asked, and craked
    /// stays.
    #[test]
    fn an_answer_starts_the_count_again() {
        let mut w = Watch::afresh();
        let three = |w: &mut Watch| {
            assert!(!w.unanswered(name("a.example")));
            assert!(!w.unanswered(name("b.example")));
            w.unanswered(name("c.example"))
        };
        assert!(!w.unanswered(name("z.example")));
        w.answered();
        assert!(three(&mut w));
        w.answered();
        assert!(!w.silent(), "answered meanwhile");
        assert!(three(&mut w));
    }

    #[test]
    fn the_servers_typed_win_over_dhcps() {
        let typed = list(&["192.0.2.53"]);
        let dhcp = list(&["198.51.100.1"]);
        assert_eq!(
            servers_to_ask(Some(&typed), Some(&dhcp), OWN),
            vec!["192.0.2.53".parse::<IpAddr>().unwrap()]
        );
        assert_eq!(
            servers_to_ask(Some(&[]), Some(&dhcp), OWN),
            vec!["198.51.100.1".parse::<IpAddr>().unwrap()]
        );
    }

    /// A Mac whose DNS doesn't come from its network service's DNS key
    /// (nothing to displace), or whose only server is the router's
    /// link-local IPv6 one, has nothing craked could ask: standing in
    /// would fail every name (a colleague's Mac: "no internet at all"
    /// while a tunnel was up).
    #[test]
    fn no_stand_in_without_a_server_to_ask() {
        assert!(!may_stand_in(None, None, OWN), "no DNS key at all");
        assert!(
            !may_stand_in(None, Some(&[]), OWN),
            "a key naming no server"
        );
        assert!(
            !may_stand_in(None, Some(&list(&["fe80::1%en0"])), OWN),
            "only the router's link-local server"
        );
        assert!(
            !may_stand_in(None, Some(&list(&["127.53.0.1"])), OWN),
            "only craked's own server"
        );
        assert!(may_stand_in(None, Some(&list(&["192.0.2.53"])), OWN));
        assert!(may_stand_in(
            None,
            Some(&list(&["fe80::1%en0", "2001:db8::53"])),
            OWN
        ));
    }
}
