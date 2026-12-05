//! What the system inside says, read from its files: resolv.conf, and the
//! kernel's route lists. Raw text in, types out.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::str::FromStr;

use crake_proto::link::{Device, Domain};

/// The files read.
#[derive(Debug, Clone, Copy)]
pub enum File {
    /// resolved's own list of servers, when it runs.
    Resolved,
    /// The system's (a container's copy of the client's).
    ResolvConf,
    /// IPv4 routes.
    Routes4,
    /// IPv6 routes.
    Routes6,
}

impl File {
    fn path(self) -> &'static str {
        match self {
            Self::Resolved => "/run/systemd/resolve/resolv.conf",
            Self::ResolvConf => "/etc/resolv.conf",
            Self::Routes4 => "/proc/net/route",
            Self::Routes6 => "/proc/net/ipv6_route",
        }
    }

    /// Its text; none where it isn't (not Linux, no resolved).
    pub fn read(self) -> Option<String> {
        std::fs::read_to_string(self.path()).ok()
    }
}

/// What a resolv.conf says.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Dns {
    pub servers: Vec<IpAddr>,
    pub domains: Vec<Domain>,
}

/// The resolv.conf lines read.
enum Keyword {
    Nameserver,
    Search,
    Domain,
}

impl FromStr for Keyword {
    type Err = ();

    fn from_str(word: &str) -> Result<Self, ()> {
        match word {
            // practices-allow types: resolv.conf's own words, read into Keyword here only
            "nameserver" => Ok(Self::Nameserver),
            // practices-allow types: resolv.conf's own words, read into Keyword here only
            "search" => Ok(Self::Search),
            // practices-allow types: resolv.conf's own words, read into Keyword here only
            "domain" => Ok(Self::Domain),
            _ => Err(()),
        }
    }
}

impl Dns {
    /// Its `nameserver` lines (resolved's stub left out: it isn't the
    /// VPN's) and its `search` and `domain` lines (the root left out).
    pub fn from_resolv_conf(text: &str) -> Self {
        let mut dns = Self::default();
        for line in text.lines() {
            let mut words = line.split_whitespace();
            match words.next().map(str::parse) {
                Some(Ok(Keyword::Nameserver)) => dns.servers.extend(
                    words
                        .next()
                        .and_then(|w| w.parse::<IpAddr>().ok())
                        .filter(|ip| !ip.is_loopback()),
                ),
                Some(Ok(Keyword::Search | Keyword::Domain)) => dns.domains.extend(
                    words
                        .map(|w| w.trim_end_matches('.'))
                        .filter(|w| !w.is_empty())
                        .map(|w| Domain(w.to_owned())),
                ),
                _ => {}
            }
        }
        dns
    }
}

/// A route, as much of it as the Hello needs.
#[derive(Debug, PartialEq, Eq)]
pub struct Route {
    pub device: Device,
    pub to: IpAddr,
    /// Its prefix's length: 0 for a default, 32 or 128 for one address.
    pub prefix_bits: u8,
    /// To one address only.
    pub host: bool,
    /// Through a router.
    pub through_router: bool,
    /// The kernel prefers the lower of two alike routes.
    // practices-allow types: the kernel's route metric, only ever compared
    pub metric: u32,
}

/// A route through a router (`RTF_GATEWAY`).
const VIA_ROUTER: u32 = 0x2;
/// An IPv6 host route's prefix.
const HOST_PREFIX6: u8 = 128;

impl Route {
    /// `/proc/net/route`: a header, then Iface, Destination, Gateway,
    /// Flags, RefCnt, Use, Metric, Mask, … in hex, addresses in the
    /// kernel's byte order.
    pub fn from_routes4(text: &str) -> Vec<Self> {
        text.lines().skip(1).filter_map(Self::from_line4).collect()
    }

    // literal: the kernel's columns, counted as it lists them, in hex
    fn from_line4(line: &str) -> Option<Self> {
        let mut fields = line.split_whitespace();
        let device = Device(fields.next()?.to_owned());
        let to = u32::from_str_radix(fields.next()?, 16).ok()?;
        let flags = u32::from_str_radix(fields.nth(1)?, 16).ok()?;
        let metric = fields.nth(2)?.parse().ok()?;
        let mask = u32::from_str_radix(fields.next()?, 16).ok()?;
        Some(Self {
            device,
            to: IpAddr::V4(Ipv4Addr::from(to.to_ne_bytes())),
            // A mask's ones, whatever their byte order: at most 32.
            prefix_bits: mask.count_ones() as u8,
            host: mask == u32::MAX,
            through_router: flags & VIA_ROUTER != 0,
            metric,
        })
    }

    /// `/proc/net/ipv6_route`: destination, its prefix, source, its
    /// prefix, next hop, metric, refcount, use, flags, device; in hex.
    pub fn from_routes6(text: &str) -> Vec<Self> {
        text.lines().filter_map(Self::from_line6).collect()
    }

    // literal: the kernel's columns, counted as it lists them, in hex
    fn from_line6(line: &str) -> Option<Self> {
        let mut fields = line.split_whitespace();
        let to = u128::from_str_radix(fields.next()?, 16).ok()?;
        let prefix = u8::from_str_radix(fields.next()?, 16).ok()?;
        let next_hop = u128::from_str_radix(fields.nth(2)?, 16).ok()?;
        let metric = u32::from_str_radix(fields.next()?, 16).ok()?;
        let device = Device(fields.nth(3)?.to_owned());
        Some(Self {
            device,
            to: IpAddr::V6(Ipv6Addr::from(to)),
            prefix_bits: prefix,
            host: prefix == HOST_PREFIX6,
            through_router: next_hop != 0,
            metric,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_containers_resolv_conf() {
        let dns = Dns::from_resolv_conf(
            "# from the client\nnameserver 10.40.0.2\nnameserver 10.40.0.3\n\
             search acme.internal corp.acme.example.\noptions ndots:0\n",
        );
        assert_eq!(
            dns.servers,
            [
                "10.40.0.2".parse::<IpAddr>().unwrap(),
                "10.40.0.3".parse().unwrap()
            ]
        );
        assert_eq!(
            dns.domains,
            [
                Domain("acme.internal".into()),
                Domain("corp.acme.example".into())
            ]
        );
    }

    #[test]
    fn resolveds_stub_and_the_root_arent_the_vpns() {
        let dns =
            Dns::from_resolv_conf("nameserver 127.0.0.53\noptions edns0 trust-ad\nsearch .\n");
        assert_eq!(dns, Dns::default());
    }

    #[test]
    fn ipv4_routes_as_the_kernel_lists_them() {
        let routes = Route::from_routes4(
            "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n\
             eth0\t500200C0\t0137D30A\t0007\t0\t0\t0\tFFFFFFFF\t0\t0\t0\n\
             eth0\t0037D30A\t00000000\t0001\t0\t0\t100\t00FFFFFF\t0\t0\t0\n",
        );
        assert_eq!(
            routes,
            [
                Route {
                    device: Device("eth0".into()),
                    to: "192.0.2.80".parse().unwrap(),
                    prefix_bits: 32,
                    host: true,
                    through_router: true,
                    metric: 0,
                },
                Route {
                    device: Device("eth0".into()),
                    to: "10.211.55.0".parse().unwrap(),
                    prefix_bits: 24,
                    host: false,
                    through_router: false,
                    metric: 100,
                },
            ]
        );
    }

    #[test]
    fn ipv6_routes_as_the_kernel_lists_them() {
        let routes = Route::from_routes6(
            "20010db8000000000000000000000050 80 00000000000000000000000000000000 00 \
             fe800000000000000000000000000001 00000400 00000001 00000000 00000003     eth0\n\
             00000000000000000000000000000000 00 00000000000000000000000000000000 00 \
             00000000000000000000000000000000 00000400 00000001 00000000 00000001     tun0\n",
        );
        assert_eq!(
            routes,
            [
                Route {
                    device: Device("eth0".into()),
                    to: "2001:db8::50".parse().unwrap(),
                    prefix_bits: 128,
                    host: true,
                    through_router: true,
                    metric: 1024,
                },
                Route {
                    device: Device("tun0".into()),
                    to: "::".parse().unwrap(),
                    prefix_bits: 0,
                    host: false,
                    through_router: false,
                    metric: 1024,
                },
            ]
        );
    }

    #[test]
    fn a_line_cut_short_is_left_out() {
        assert_eq!(Route::from_routes4("Iface\nEth0\t500200C0\n"), []);
        assert_eq!(Route::from_routes6("20010db8 80\n"), []);
    }
}
