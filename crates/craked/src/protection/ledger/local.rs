//! The network the computer is on, when a protected range covers it too: its
//! router and DNS do what a connection needs, and nothing more.

use std::net::IpAddr;

use super::super::Refused;
use super::super::span::Span;
use super::Authority;

/// One time on one network, counted up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in super::super) struct NetworkId(pub u64);

/// What the filter can tell apart, each more than the one before.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in super::super) enum Sight {
    Nothing,
    /// A gateway's own work (neighbours, DHCP) from other traffic.
    Ports,
    /// A company's names from public ones: every lookup goes through Crake.
    Names,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct Network {
    pub id: NetworkId,
    pub subnet: Span,
    pub router: Option<IpAddr>,
    pub resolvers: Vec<IpAddr>,
    pub sight: Sight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Function {
    Gateway,
    Lookup,
}

/// What kind of name is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Question {
    Public,
    Company,
    Unknown,
}

/// Why the router or DNS stays blocked, for the person to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Unclear {
    ProtectedByItself,
    NotLocal,
    CannotTell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) struct Conflict {
    pub addr: IpAddr,
    pub why: Unclear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) struct Allowed {
    pub addr: IpAddr,
    pub function: Function,
}

impl Authority {
    /// The computer is on `network` now. Whatever another one was allowed ends.
    pub fn joined(&mut self, network: Network) -> Result<(), Refused> {
        if self.lost {
            return Err(Refused::Unconfirmed);
        }
        if self.last_network.is_some_and(|last| network.id <= last) {
            return Err(Refused::Stale);
        }
        self.last_network = Some(network.id);
        self.network = Some(network);
        self.changed();
        Ok(())
    }

    pub fn left(&mut self, id: NetworkId) -> Result<(), Refused> {
        if self.network.as_ref().map(|n| n.id) != Some(id) {
            return Err(Refused::Stale);
        }
        self.network = None;
        self.changed();
        Ok(())
    }

    /// What the network's own machines would do, where a range covers them.
    fn local(&self) -> Vec<Result<Allowed, Conflict>> {
        let Some(network) = &self.network else {
            return Vec::new();
        };
        let ask = |addr, function| Allowed { addr, function };
        let router = network.router.iter().map(|a| ask(*a, Function::Gateway));
        let resolvers = network.resolvers.iter().map(|a| ask(*a, Function::Lookup));
        let covered = router.chain(resolvers).filter(|w| self.covers(w));
        covered.map(|w| self.judge(network, w)).collect()
    }

    /// One in a range under review isn't blocked, but Crake asks nothing of
    /// it on its own.
    fn covers(&self, wanted: &Allowed) -> bool {
        let blocked = !self.is_held(Span::host(wanted.addr));
        !self.may_go_direct(wanted.addr) && (wanted.function == Function::Lookup || blocked)
    }

    fn judge(&self, network: &Network, wanted: Allowed) -> Result<Allowed, Conflict> {
        let host = Span::host(wanted.addr);
        let needs = match wanted.function {
            Function::Gateway => Sight::Ports,
            Function::Lookup => Sight::Names,
        };
        let why = if self.spans().contains(&host) {
            Unclear::ProtectedByItself
        } else if !network.subnet.contains(host) {
            Unclear::NotLocal
        } else if network.sight < needs {
            Unclear::CannotTell
        } else {
            return Ok(wanted);
        };
        Err(Conflict {
            addr: wanted.addr,
            why,
        })
    }

    pub fn allowed_locally(&self) -> Vec<Allowed> {
        self.local().into_iter().filter_map(Result::ok).collect()
    }

    pub fn conflicts(&self) -> Vec<Conflict> {
        self.local().into_iter().filter_map(Result::err).collect()
    }

    /// Whether Crake may ask `resolver`, outside any tunnel, for such a name.
    pub fn may_ask(&self, resolver: IpAddr, question: Question) -> bool {
        let lookup = Allowed {
            addr: resolver,
            function: Function::Lookup,
        };
        question == Question::Public
            && (self.may_go_direct(resolver) || self.allowed_locally().contains(&lookup))
    }
}
