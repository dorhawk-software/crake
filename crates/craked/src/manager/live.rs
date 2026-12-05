//! What goes where right now, for the app's Traffic window (D-Bus `Live`):
//! the counters of the computer's devices and each tunnel's, and the open
//! connections (where the system lists them) with the way each takes.
//! Looked at only while the window asks; nothing is kept or logged.

use std::collections::HashSet;
use std::net::IpAddr;

use crake_proto::TunnelState;
use crake_proto::live::{Connection, Live};

use super::Manager;
use crate::flows::Flow;

/// DNS questions: lookups, not traffic worth drawing.
const DNS_PORT: u16 = 53;

impl Manager {
    pub async fn live(&self) -> Live {
        let (physical, tunnels) = self.traffic.now();
        // Only where craked really routes (not its tests' stand-ins).
        let flows = if self.routing.is_real() {
            tokio::task::spawn_blocking(crate::conntrack::open_connections)
                .await
                .ok()
                .flatten()
        } else {
            None
        };
        let connections = flows.map(|flows| {
            let local = crate::probe::Local::load();
            let inside = self.addresses_inside();
            let (full, gateways) = self.full_and_gateways();
            flows
                .into_iter()
                .filter(|(f, _)| shown(f, &local, &inside))
                .map(|(f, bytes)| Connection {
                    tunnel: self.way(f.dst, full.as_deref(), &gateways, &local),
                    name: self.name_for(f.dst),
                    src: f.src,
                    sport: f.sport,
                    dst: f.dst,
                    dport: f.dport,
                    udp: f.udp,
                    bytes,
                })
                .collect()
        });
        Live {
            physical,
            tunnels,
            connections,
        }
    }

    /// This computer's addresses inside its tunnels.
    fn addresses_inside(&self) -> HashSet<IpAddr> {
        let tunnels = self.tunnels.lock().unwrap();
        tunnels
            .values()
            .filter_map(|e| e.info.as_ref())
            .flat_map(|i| {
                let v6 = i.address6.map(|(a, _)| IpAddr::V6(a));
                i.address.map(IpAddr::V4).into_iter().chain(v6)
            })
            .collect()
    }

    /// The full tunnel that's up, if any, and every tunnel's gateway (which
    /// is reached directly, a full tunnel's too).
    pub(super) fn full_and_gateways(&self) -> (Option<String>, Vec<IpAddr>) {
        let tunnels = self.tunnels.lock().unwrap();
        let gateways = tunnels
            .values()
            .filter_map(|e| e.info.as_ref())
            .flat_map(|i| i.gateways().0)
            .collect();
        let up: Vec<String> = tunnels
            .iter()
            .filter(|(_, e)| e.state == TunnelState::Connected)
            .map(|(n, _)| n.clone())
            .collect();
        drop(tunnels);
        let full = up
            .into_iter()
            .find(|n| self.learning(n) == crate::policy::Learning::FullTunnel);
        (full, gateways)
    }

    /// The tunnel `dst` goes through: the one that learned or pinned it,
    /// else a full tunnel (not for its gateway or the local network); None
    /// for direct.
    pub(super) fn way(
        &self,
        dst: IpAddr,
        full: Option<&str>,
        gateways: &[IpAddr],
        local: &crate::probe::Local,
    ) -> Option<String> {
        self.owner_of(dst, "").or_else(|| {
            full.filter(|_| !gateways.contains(&dst) && !local.on_link(dst))
                .map(str::to_owned)
        })
    }
}

/// This computer's own connections out: not ones coming in, nothing to
/// itself, no DNS questions. Where the route picks a connection's address
/// (macOS, Windows) one through a tunnel comes from the tunnel's; until
/// 2026-12-01 those were left out, and a tunnel there had no destinations.
fn shown(f: &Flow, local: &crate::probe::Local, inside: &HashSet<IpAddr>) -> bool {
    let own = |ip| local.is_own(ip) || inside.contains(&ip);
    own(f.src)
        && !own(f.dst)
        && !f.dst.is_loopback()
        && !f.dst.is_multicast()
        && !f.dst.is_unspecified()
        && f.dport != DNS_PORT
}

#[cfg(test)]
mod tests {
    use super::*;

    /// This computer inside ACME's tunnel, and a host there.
    const INSIDE: [u8; 4] = [10, 40, 255, 50];
    const GIT: [u8; 4] = [10, 40, 1, 10];
    /// Another VPN client's tunnel.
    const ELSEWHERE: [u8; 4] = [198, 51, 100, 50];

    fn flow(src: [u8; 4], dst: [u8; 4]) -> Flow {
        Flow {
            src: src.into(),
            dst: dst.into(),
            sport: 50_000,
            dport: 443,
            udp: false,
        }
    }

    fn is_shown(flow: &Flow) -> bool {
        let local = crate::probe::Local::load();
        shown(flow, &local, &HashSet::from([INSIDE.into()]))
    }

    #[test]
    fn a_connection_from_a_tunnels_address_is_shown() {
        assert!(is_shown(&flow(INSIDE, GIT)));
        let lookup = Flow {
            dport: DNS_PORT,
            ..flow(INSIDE, GIT)
        };
        assert!(!is_shown(&lookup), "a lookup");
        assert!(!is_shown(&flow(INSIDE, INSIDE)), "to itself");
        assert!(!is_shown(&flow(GIT, INSIDE)), "coming in");
        assert!(!is_shown(&flow(ELSEWHERE, GIT)), "another client's");
    }
}
