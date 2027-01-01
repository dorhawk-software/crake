//! Whose a name is, and the way an address goes: the decisions a check
//! reads, never makes.

use super::*;
use crate::settings::Never;

/// Who an app's question about a name reaches.
#[derive(Debug, Clone)]
pub(super) enum Route {
    /// One of this tunnel's names.
    Tunnel(Up, Domain),
    /// Everything goes through this tunnel.
    Everything(Up),
    /// You added it to this tunnel.
    Added(Up),
    Never,
    LeftOut(Tunnel),
    /// Kept private for a tunnel that's off.
    Off(Domain, Tunnel),
    Connecting(Domain, Tunnel),
    /// The network's DNS, then the tunnels'.
    Anyone,
}

impl Route {
    pub fn because(&self) -> Because {
        match self {
            Self::Tunnel(up, domain) => Because::Domain(domain.clone(), up.label.clone()),
            Self::Everything(up) => Because::Everything(up.label.clone()),
            Self::Added(up) => Because::Added(up.label.clone()),
            Self::Never => Because::Never,
            Self::LeftOut(tunnel) => Because::LeftOut(tunnel.clone()),
            Self::Off(domain, tunnel) | Self::Connecting(domain, tunnel) => {
                Because::Domain(domain.clone(), tunnel.clone())
            }
            Self::Anyone => Because::Anyone,
        }
    }
}

/// A tunnel one of whose domains has the name.
struct Owner {
    name: String,
    domain: Domain,
    routed: bool,
    connecting: bool,
}

impl Manager {
    /// The tunnels that are up and have DNS servers, in try order.
    pub(super) fn ups(&self) -> Vec<Up> {
        let named = self.routed_tunnels().into_iter().map(|(name, ..)| name);
        named.filter_map(|name| self.up(&name)).collect()
    }

    fn up(&self, name: &str) -> Option<Up> {
        let map = self.tunnels.lock().unwrap();
        let entry = map.get(name).filter(|e| e.routed)?;
        let info = entry.info.as_ref()?;
        let v4 = info.dns.iter().copied().map(IpAddr::V4);
        let v6 = info.dns6.iter().copied().map(IpAddr::V6);
        Some(Up {
            name: name.to_owned(),
            label: Tunnel(entry.config.display().to_owned()),
            servers: Servers {
                device: Some(world::Device(info.device.clone())),
                addresses: v4.chain(v6).collect(),
            },
            path: Path::Marked(crate::routing::ids(entry.index).mark),
        })
    }

    /// The tunnels asked about a name the network doesn't know.
    pub(super) fn rescuers(&self, name: &Name) -> Vec<Up> {
        let mut ups = self.ups();
        ups.retain(|up| {
            let learning = self.learning(&up.name);
            learning != Learning::FullTunnel && !learning.leaves_out(name.as_str())
        });
        ups
    }

    /// The tunnels whose organisation has `name`: they may know another
    /// address for it than the network does.
    pub(super) fn insiders(&self, name: &Name) -> Vec<Up> {
        if !self.asks_tunnels(name.as_str()) {
            return Vec::new();
        }
        let mut ups = self.rescuers(name);
        ups.retain(|up| {
            self.organisation(&up.name)
                .is_some_and(|org| dns::in_domains(name.as_str(), &[org]))
        });
        ups
    }

    /// Whether `tunnel` may have any of `found`: a managed tunnel answers only
    /// for what its policy allows.
    // practices-allow types: a tunnel's name, the key every Manager call takes
    pub(super) fn takes_any(&self, tunnel: &str, name: &Name, found: &[IpAddr]) -> bool {
        let learning = self.learning(tunnel);
        let mut found = found.iter();
        found.any(|a| learning.allows(Some(name.as_str()), *a))
    }

    /// The network's own DNS servers (Linux lists the tunnels' with them).
    pub(super) fn networks_servers(&self) -> Servers {
        let tunnels: Vec<IpAddr> = self
            .ups()
            .into_iter()
            .flat_map(|up| up.servers.addresses)
            .collect();
        let mut addresses = crate::sys::networks_dns();
        addresses.retain(|server| !tunnels.contains(server));
        Servers {
            device: None,
            addresses,
        }
    }

    /// Whose `name` is, as Crake's DNS decides it for an app.
    pub(super) fn route_of(&self, name: &Name) -> Route {
        let owner = self.owner_of_name(name);
        if let Some(Owner { name: tunnel, .. }) = owner.as_ref().filter(|o| o.routed)
            && let Some(around) = self.goes_past(tunnel, name)
        {
            return around;
        }
        match owner {
            Some(owner) if owner.routed => {
                let up = self.up(&owner.name);
                return up.map_or(Route::Anyone, |up| self.as_linked(up, name, owner.domain));
            }
            Some(owner) if self.settings.lock().unwrap().keep_private => {
                let tunnel = Tunnel(self.label(&owner.name));
                return if owner.connecting {
                    Route::Connecting(owner.domain, tunnel)
                } else {
                    Route::Off(owner.domain, tunnel)
                };
            }
            _ => {}
        }
        if let Some(up) = self.full_tunnel() {
            return Route::Everything(up);
        }
        if self.settings.lock().unwrap().never().lists(name.as_str()) {
            return Route::Never;
        }
        let added = self.following(name).and_then(|way| self.up(way.tunnel()));
        added.map_or(Route::Anyone, Route::Added)
    }

    /// Linux asks a tunnel's DNS about its domains' names even when a list
    /// keeps them out of it (docs/engineering/not-now.md).
    // practices-allow types: a tunnel's name, the key every Manager call takes
    fn goes_past(&self, tunnel: &str, name: &Name) -> Option<Route> {
        let lists = |never: Never| never.lists(name.as_str());
        if cfg!(target_os = "linux") || !lists(self.never_through(tunnel)) {
            return None;
        }
        let everywhere = self.settings.lock().unwrap().never();
        Some(if lists(everywhere) {
            Route::Never
        } else {
            Route::LeftOut(Tunnel(self.label(tunnel)))
        })
    }

    /// `up`, asked through the link craked's own DNS server has for it now
    /// (Windows, macOS): the one an app's question takes, right or wrong.
    fn as_linked(&self, mut up: Up, name: &Name, domain: Domain) -> Route {
        if let Some(servers) = crate::sys::linked_servers(name) {
            up.servers = servers.into();
        }
        Route::Tunnel(up, domain)
    }

    fn full_tunnel(&self) -> Option<Up> {
        let (full, _) = self.full_and_gateways();
        self.up(&full?)
    }

    /// The tunnel whose domain fits `name` closest; one that's up before
    /// one that's off.
    fn owner_of_name(&self, name: &Name) -> Option<Owner> {
        let map = self.tunnels.lock().unwrap();
        let store = self.hosts.lock().unwrap();
        let owners = map.values().filter_map(|e| {
            let pushed = e.info.iter().flat_map(|i| &i.domains);
            let saved = store.tunnels.get(&e.config.name).map(|t| &t.domains);
            let saved = saved.into_iter().flatten().filter(|_| !e.routed);
            let fits = pushed
                .chain(saved)
                .chain(&e.config.dns_domains)
                .map(|d| dns::normalize(d))
                .filter(|d| dns::in_domains(name.as_str(), std::slice::from_ref(d)));
            Some(Owner {
                domain: Domain(fits.max_by_key(String::len)?),
                name: e.config.name.clone(),
                routed: e.routed,
                connecting: e.state == TunnelState::Connecting,
            })
        });
        owners.max_by_key(|o| (o.domain.0.len(), o.routed))
    }

    /// The tunnel an address goes through now.
    pub(super) fn goes_now(&self, address: IpAddr) -> Option<Turn> {
        let (full, gateways) = self.full_and_gateways();
        let local = crate::probe::Local::load();
        let tunnel = self.way(address, full.as_deref(), &gateways, &local)?;
        let up = self.up(&tunnel)?;
        Some(Turn {
            up,
            when: When::Now,
        })
    }

    /// `up`, if its answer would send `address` through it, and when
    /// (`learn_answer` and `follow_addrs`, which do).
    pub(super) fn would_take(&self, up: &Up, name: &Name, address: IpAddr) -> Option<Turn> {
        let tunnel = up.name.as_str();
        let known_as = Some(name.as_str());
        let added = self.following(name).is_some_and(|w| w.tunnel() == tunnel);
        let learning = if added {
            self.by_hand(tunnel)
        } else {
            self.learning(tunnel)
        };
        let Guarded { label, gateways } = self.prepare(tunnel).ok()?;
        let kept_out = self.never_through(tunnel).covers(known_as, address)
            || self.is_direct(tunnel, address)
            || guard(&label, Target::host(address), &gateways).is_err();
        if kept_out || !learning.allows(known_as, address) {
            return None;
        }
        Some(Turn {
            up: up.clone(),
            when: if added {
                When::Opened
            } else {
                self.when(tunnel)
            },
        })
    }

    /// When a host `tunnel` is found to have goes through it.
    // practices-allow types: a tunnel's name, the key every Manager call takes
    fn when(&self, tunnel: &str) -> When {
        if self.asks(tunnel) {
            When::Asked
        } else {
            When::Opened
        }
    }

    /// The tunnels Crake would try for an address that doesn't answer
    /// directly (`probe_candidacy`).
    pub(super) fn may_learn(&self, address: IpAddr, name: Option<&Name>) -> Vec<Turn> {
        let name = name.map(Name::to_string).or(self.name_for(address));
        if !self.cfg.probing
            || Target::host(address).check_routable().is_err()
            || self.never(name.as_deref(), address)
            || crate::probe::Local::load().is_the_networks(address)
        {
            return Vec::new();
        }
        let candidates = self.probe_candidates(address, name.as_deref()).into_iter();
        candidates
            .filter_map(|(tunnel, ..)| {
                Some(Turn {
                    up: self.up(&tunnel)?,
                    when: self.when(&tunnel),
                })
            })
            .collect()
    }
}
