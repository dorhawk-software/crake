//! The address of Crake's own device for a tunnel that is another machine.
//! Nothing leaves with it: the engine ends every connection on this
//! computer, and what goes through the device is masqueraded to it like any
//! tunnel's. It only has to be no other device's.
//!
//! IPv4 from 198.18.0.0/15 (RFC 2544's benchmarking range: not routed on
//! the internet and rare on a LAN), not 100.64.0.0/10, which carrier NAT and
//! Tailscale use. IPv6 from a unique local /48 of Crake's own (RFC 4193, its
//! Global ID drawn at random on 2026-12-04). Decided 2026-12-04, without the
//! user: an address nobody sees.

use std::net::{Ipv4Addr, Ipv6Addr};

/// The first IPv4 address tried.
const FIRST4: Ipv4Addr = Ipv4Addr::new(198, 18, 0, 1);
/// Crake's unique local prefix, fd5f:9b2c:1d3e::/48; its first subnet.
const PREFIX6: [u16; 4] = [0xfd5f, 0x9b2c, 0x1d3e, 0];
/// How many addresses are tried in each family: more tunnels than anyone
/// has, well inside the /15 and the /64.
const TRIED: u32 = 256;

/// The addresses of one tunnel's device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Own {
    pub v4: Ipv4Addr,
    pub v6: Ipv6Addr,
}

impl Own {
    /// The first of each family that no device has.
    pub fn first_free(taken4: &[Ipv4Addr], taken6: &[Ipv6Addr]) -> Option<Self> {
        Some(Self {
            v4: pick4(taken4)?,
            v6: pick6(taken6)?,
        })
    }
}

/// The first address of the range no device has.
fn pick4(taken: &[Ipv4Addr]) -> Option<Ipv4Addr> {
    (0..TRIED)
        .map(|n| Ipv4Addr::from(u32::from(FIRST4) + n))
        .find(|a| !taken.contains(a))
}

/// The same for IPv6.
fn pick6(taken: &[Ipv6Addr]) -> Option<Ipv6Addr> {
    (1..=TRIED)
        .map(|n| {
            let [a, b, c, d] = PREFIX6;
            Ipv6Addr::from(u128::from(Ipv6Addr::new(a, b, c, d, 0, 0, 0, 0)) + u128::from(n))
        })
        .find(|a| !taken.contains(a))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_address_no_device_has() {
        assert_eq!(pick4(&[]), Some(Ipv4Addr::new(198, 18, 0, 1)));
        let first = [Ipv4Addr::new(198, 18, 0, 1), Ipv4Addr::new(10, 0, 0, 1)];
        assert_eq!(pick4(&first), Some(Ipv4Addr::new(198, 18, 0, 2)));
        assert_eq!(pick6(&[]), "fd5f:9b2c:1d3e::1".parse().ok());
        let first6 = ["fd5f:9b2c:1d3e::1".parse().unwrap()];
        assert_eq!(pick6(&first6), "fd5f:9b2c:1d3e::2".parse().ok());
    }

    #[test]
    fn none_when_every_one_is_taken() {
        let all: Vec<_> = (0..TRIED)
            .map(|n| Ipv4Addr::from(u32::from(FIRST4) + n))
            .collect();
        assert_eq!(pick4(&all), None);
    }
}
