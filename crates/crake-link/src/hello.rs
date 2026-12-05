//! The helper's Hello, and the VPN as it looks from inside: up while
//! the device it keeps to has an address (a given source address always
//! is; `auto` while a VPN holds the way to the internet), and then:
//!
//! - Its addresses: the device's, the source address it was given, or
//!   with `auto` the one the way out leaves from now.
//! - Its DNS: resolved's list of servers when the system runs resolved
//!   (its `/etc/resolv.conf` names only the stub, 127.0.0.53), else
//!   `/etc/resolv.conf` (a container's copy of the client's).
//! - Its gateways: host routes through a router, which openconnect's
//!   script and FortiClient add for the VPN server itself so it stays off
//!   the VPN (seen in a VM 2026-12-02; openconnect's in a container: not
//!   verified).

use std::cmp::Reverse;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::time::Duration;

use crake_proto::link::{Hello, Helper, Inside, VERSION, Via, Vpn};
use tokio::sync::watch;

use crate::system::{Dns, File, Route};

/// How often the VPN's state is looked at.
const LOOK_EVERY: Duration = Duration::from_secs(1);
/// Somewhere on the internet, to ask the kernel which way it goes there:
/// TEST-NET-1's first address (RFC 5737), never anyone's, and nothing is
/// sent to it.
// literal: TEST-NET-1's first address and the discard port
const SOMEWHERE: (Ipv4Addr, u16) = (Ipv4Addr::new(192, 0, 2, 1), 9);

/// The Hello for `via`.
pub fn hello(via: Via) -> Hello {
    Hello {
        version: VERSION,
        helper: helper(),
        via,
    }
}

/// The VPN now, from what this system says.
pub fn vpn(via: &Via) -> Vpn {
    let mut routes = Route::from_routes4(&File::Routes4.read().unwrap_or_default());
    routes.extend(Route::from_routes6(
        &File::Routes6.read().unwrap_or_default(),
    ));
    let addresses = addresses(via, &routes);
    if addresses.is_empty() {
        return Vpn::Down;
    }
    let resolv = File::Resolved.read().or_else(|| File::ResolvConf.read());
    let dns = Dns::from_resolv_conf(&resolv.unwrap_or_default());
    Vpn::Up(Inside {
        addresses,
        gateways: gateways(&routes, via),
        dns: dns.servers,
        domains: dns.domains,
    })
}

/// The VPN's state, looked at every second for as long as anyone listens;
/// a change is sent at once.
pub fn watching(via: Via) -> watch::Receiver<Vpn> {
    let (tx, rx) = watch::channel(vpn(&via));
    tokio::spawn(async move {
        while !tx.is_closed() {
            tokio::time::sleep(LOOK_EVERY).await;
            let now = vpn(&via);
            tx.send_if_modified(|was| {
                let changed = *was != now;
                *was = now;
                changed
            });
        }
    });
    rx
}

/// This helper and its version.
pub fn helper() -> Helper {
    Helper(format!("crake-link {}", env!("CARGO_PKG_VERSION")))
}

/// Host routes through a router, except on the VPN's own device.
fn gateways(routes: &[Route], via: &Via) -> Vec<IpAddr> {
    routes
        .iter()
        .filter(|r| r.host && r.through_router)
        .filter(|r| !matches!(via, Via::Device { name } if *name == r.device))
        .map(|r| r.to)
        .collect()
}

fn addresses(via: &Via, routes: &[Route]) -> Vec<IpAddr> {
    match via {
        Via::Source { address } => vec![*address],
        Via::Device { name } => on_device(&name.0),
        Via::Auto if a_vpn_holds_the_way_out(routes) => default_source().into_iter().collect(),
        Via::Auto => Vec::new(),
    }
}

/// Whether a VPN holds this machine's way to the internet: the IPv4 route
/// the kernel takes there (the longest prefix, then the lowest metric) is
/// anything but a default through a router. FortiClient in a VM adds a
/// default with no router on the ethernet, ahead of the old one; a
/// client's own device takes the default, or its two halves (OpenVPN's
/// 0.0.0.0/1 and 128.0.0.0/1). Not seen: a VPN that swaps the default
/// for its own through a router, or routes by marks in a table of its
/// own (WireGuard): name its device instead.
fn a_vpn_holds_the_way_out(routes: &[Route]) -> bool {
    let there = u32::from(SOMEWHERE.0);
    routes
        .iter()
        .filter(|r| match r.to {
            IpAddr::V4(to) => {
                let bits = u32::from(r.prefix_bits);
                let mask = u32::MAX.checked_shl(Ipv4Addr::BITS - bits).unwrap_or(0);
                u32::from(to) & mask == there & mask
            }
            IpAddr::V6(_) => false,
        })
        .min_by_key(|r| (Reverse(r.prefix_bits), r.metric))
        .is_some_and(|r| r.prefix_bits > 0 || !r.through_router)
}

/// The address this machine's way to the internet leaves from: a UDP
/// socket "connected" there (nothing is sent) says which one the kernel
/// would use.
pub fn default_source() -> Option<IpAddr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect(SocketAddr::from(SOMEWHERE)).ok()?;
    socket.local_addr().ok().map(|a| a.ip())
}

#[cfg(target_os = "linux")]
fn on_device(name: &str) -> Vec<IpAddr> {
    let v4 = crake_os::unix::interfaces()
        .into_iter()
        .filter(|(device, ..)| device == name)
        .map(|(_, address, _)| IpAddr::V4(address));
    let v6 = crake_os::unix::interfaces6()
        .into_iter()
        .filter(|(device, ..)| device == name)
        .map(|(_, address, _)| IpAddr::V6(address));
    v4.chain(v6).collect()
}

#[cfg(not(target_os = "linux"))]
fn on_device(_: &str) -> Vec<IpAddr> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use crake_proto::link::Device;

    use super::*;

    fn eth0() -> Device {
        Device("eth0".into())
    }

    fn ip(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    // practices-allow types: a route as `ip route` shows it, for the tests
    fn route(device: Device, to: &str, prefix_bits: u8, through_router: bool) -> Route {
        let to = ip(to);
        Route {
            device,
            to,
            prefix_bits,
            host: prefix_bits == if to.is_ipv4() { 32 } else { 128 },
            through_router,
            metric: 0,
        }
    }

    /// `--source auto`: up while a VPN holds the way to the internet,
    /// down while the machine's own default through its router does.
    #[test]
    fn auto_is_up_while_a_vpn_holds_the_way_out() {
        let home = || Route {
            metric: 100,
            ..route(eth0(), "0.0.0.0", 0, true)
        };
        let lan = || Route {
            metric: 100,
            ..route(eth0(), "10.211.55.0", 24, false)
        };
        assert!(!a_vpn_holds_the_way_out(&[home(), lan()]), "no VPN yet");
        // FortiClient in a VM (2026-12-02): a default with no router, ahead.
        let forti = route(eth0(), "0.0.0.0", 0, false);
        assert!(a_vpn_holds_the_way_out(&[home(), forti, lan()]));
        // Behind the old default by its metric, it doesn't hold the way.
        let behind = Route {
            metric: 200,
            ..route(eth0(), "0.0.0.0", 0, false)
        };
        assert!(!a_vpn_holds_the_way_out(&[home(), behind, lan()]));
        // OpenVPN's two halves through its own router on tun0.
        let tun = || Device("tun0".into());
        let halves = [
            home(),
            route(tun(), "0.0.0.0", 1, true),
            route(tun(), "128.0.0.0", 1, true),
        ];
        assert!(a_vpn_holds_the_way_out(&halves));
        // A split VPN routes only its own networks: the way out is home's.
        let split = [home(), route(tun(), "10.40.0.0", 16, false)];
        assert!(!a_vpn_holds_the_way_out(&split));
        // IPv6 routes say nothing about it; no route at all is no VPN.
        assert!(!a_vpn_holds_the_way_out(&[route(tun(), "::", 0, false)]));
        assert!(!a_vpn_holds_the_way_out(&[]));
    }

    #[test]
    fn auto_while_nothing_holds_the_way_out_is_down() {
        assert_eq!(addresses(&Via::Auto, &[]), Vec::<IpAddr>::new());
    }

    #[test]
    fn the_way_out_s_address_is_one_of_this_machine_s() {
        // None where there is no default route (a container with no
        // network); else an address sockets here can bind to.
        if let Some(address) = default_source() {
            assert!(!address.is_unspecified());
            UdpSocket::bind((address, 0)).unwrap();
        }
    }

    #[test]
    fn the_vpn_servers_route_is_its_gateway() {
        // A VM with FortiClient (2026-12-02's shape): the VPN's default on
        // eth0 with no router, the old default, a host route to the VPN
        // server through the old router, and the local network.
        let routes = [
            route(eth0(), "0.0.0.0", 0, false),
            route(eth0(), "0.0.0.0", 0, true),
            route(eth0(), "192.0.2.80", 32, true),
            route(eth0(), "10.211.55.0", 24, false),
        ];
        let address = "172.20.104.252".parse().unwrap();
        assert_eq!(
            gateways(&routes, &Via::Source { address }),
            ["192.0.2.80".parse::<IpAddr>().unwrap()]
        );
    }

    #[test]
    fn a_host_route_on_the_vpns_own_device_isnt_a_gateway() {
        let routes = [
            route(Device("tun0".into()), "10.40.1.14", 32, true),
            route(eth0(), "2001:db8::50", 128, true),
        ];
        let via = Via::Device {
            name: Device("tun0".into()),
        };
        assert_eq!(
            gateways(&routes, &via),
            ["2001:db8::50".parse::<IpAddr>().unwrap()]
        );
    }

    /// What an up VPN is; a test fails on a down one.
    fn inside(vpn: Vpn) -> Inside {
        match vpn {
            Vpn::Up(inside) => inside,
            Vpn::Down => panic!("the VPN was down"),
        }
    }

    #[test]
    fn a_source_address_is_the_vpns_address() {
        let address: IpAddr = "172.20.104.252".parse().unwrap();
        let via = Via::Source { address };
        assert_eq!(inside(vpn(&via)).addresses, [address]);
        let hello = hello(via);
        assert_eq!(hello.agrees(), Ok(()));
        assert_eq!(
            hello.helper,
            Helper(format!("crake-link {}", env!("CARGO_PKG_VERSION")))
        );
    }

    /// Looked at every second, and said again only when it changed: a
    /// source address is up, and stays so.
    #[tokio::test(start_paused = true)]
    async fn the_vpn_is_watched_and_only_a_change_is_said() {
        let address: IpAddr = "172.20.104.252".parse().unwrap();
        let mut watched = watching(Via::Source { address });
        assert_eq!(
            inside(watched.borrow_and_update().clone()).addresses,
            [address]
        );
        tokio::time::sleep(LOOK_EVERY * 3).await;
        assert!(!watched.has_changed().unwrap(), "said again unchanged");
        drop(watched);
        tokio::time::sleep(LOOK_EVERY * 2).await;
    }

    #[test]
    fn a_device_that_isnt_there_is_a_vpn_thats_down() {
        let via = Via::Device {
            name: Device("crake-none0".into()),
        };
        assert_eq!(vpn(&via), Vpn::Down);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_devices_addresses_are_the_vpns() {
        let addresses = inside(vpn(&Via::Device {
            name: Device("lo".into()),
        }))
        .addresses;
        assert!(
            addresses.contains(&"127.0.0.1".parse().unwrap()),
            "{addresses:?}"
        );
    }
}
