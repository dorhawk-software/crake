//! The next hop for an IPv4 route on a tap-windows6 adapter, worked out
//! with nothing of Windows in it (so its tests run everywhere). The driver
//! in TUN mode answers ARP only for the network the VPN client gave it:
//! openconnect gives it 0.0.0.0/0, so every address answers; openvpn its
//! own subnet (10.8.0.0/24, say). A host outside that subnet routed
//! "on the link" waits for an ARP answer that never comes, and Windows
//! never sends its packets (the user's Windows VM, 2026-12-06: a name
//! routed before its first packet, then a time-out). Through a neighbour
//! inside the subnet the driver takes the packet, and the client sends it
//! by its destination, as openvpn's own routes do through its gateway.

use std::net::Ipv4Addr;

/// A subnet with no neighbour to go through: /31 and /32.
const LEAST_HOSTS_PREFIX: u8 = 30;

/// An adapter's IPv4 address and its subnet: `own/prefix_bits`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnLink {
    pub own: Ipv4Addr,
    pub prefix_bits: u8,
}

impl OnLink {
    /// The tunnel's own address among an adapter's: not the link-local
    /// one Windows gives an adapter while it waits for DHCP (169.254/16),
    /// which tap-windows6 holds beside craked's for a moment after "up"
    /// (the user's Windows VM, 2026-12-07: a known host routed at "up"
    /// went via 169.254.0.1, which never answers ARP, so Windows sent it
    /// out the other network and the company's GitLab didn't load).
    pub fn tunnels(addresses: impl IntoIterator<Item = Self>) -> Option<Self> {
        addresses.into_iter().find(|a| !a.own.is_link_local())
    }

    /// The neighbour to route `dest` through; None when `dest` is on the
    /// link already (inside the subnet), or the subnet has no one else.
    pub fn tap_next_hop(self, dest: Ipv4Addr) -> Option<Ipv4Addr> {
        if self.prefix_bits == 0 || self.prefix_bits > LEAST_HOSTS_PREFIX {
            return None;
        }
        let mask = u32::MAX << (u32::BITS - u32::from(self.prefix_bits));
        let network = u32::from(self.own) & mask;
        if u32::from(dest) & mask == network {
            return None;
        }
        let first = Ipv4Addr::from(network + 1);
        Some(if first == self.own {
            Ipv4Addr::from(network + 2)
        } else {
            first
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> Ipv4Addr {
        s.parse().unwrap()
    }

    #[test]
    fn the_tunnels_address_is_not_the_link_local_one() {
        let apipa = OnLink {
            own: ip("169.254.239.38"),
            prefix_bits: 16,
        };
        let own = OnLink {
            own: ip("10.40.254.49"),
            prefix_bits: 24,
        };
        assert_eq!(OnLink::tunnels([apipa, own]), Some(own));
        assert_eq!(OnLink::tunnels([own, apipa]), Some(own));
        // Only the link-local one yet: no neighbour to name.
        assert_eq!(OnLink::tunnels([apipa]), None);
        assert_eq!(
            OnLink::tunnels([apipa, own]).and_then(|a| a.tap_next_hop(ip("10.70.1.4"))),
            Some(ip("10.40.254.1"))
        );
    }

    fn tap_v4_next_hop(own: Ipv4Addr, prefix_bits: u8, dest: Ipv4Addr) -> Option<Ipv4Addr> {
        OnLink { own, prefix_bits }.tap_next_hop(dest)
    }

    #[test]
    fn a_host_outside_the_subnet_goes_through_its_first_neighbour() {
        let own = ip("10.8.0.254");
        assert_eq!(
            tap_v4_next_hop(own, 24, ip("10.70.1.4")),
            Some(ip("10.8.0.1"))
        );
        // Inside the subnet: on the link, as its DNS server is.
        assert_eq!(tap_v4_next_hop(own, 24, ip("10.8.0.1")), None);
        // The first host is the adapter's own: the next one.
        assert_eq!(
            tap_v4_next_hop(ip("10.40.254.1"), 24, ip("10.70.1.4")),
            Some(ip("10.40.254.2"))
        );
        // No one else in a /31 or /32; a /0 holds every address.
        assert_eq!(tap_v4_next_hop(own, 32, ip("10.70.1.4")), None);
        assert_eq!(tap_v4_next_hop(own, 31, ip("10.70.1.4")), None);
        assert_eq!(tap_v4_next_hop(own, 0, ip("10.70.1.4")), None);
    }
}
