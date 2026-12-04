//! The helper's Hello: the VPN as it looks from inside.
//!
//! - Its addresses: the device's, or the source address it was given.
//! - Its DNS: resolved's list of servers when the system runs resolved
//!   (its `/etc/resolv.conf` names only the stub, 127.0.0.53), else
//!   `/etc/resolv.conf` (a container's copy of the client's).
//! - Its gateways: host routes through a router, which openconnect's
//!   script and FortiClient add for the VPN server itself so it stays off
//!   the VPN (seen in a VM 2026-12-02; openconnect's in a container: not
//!   verified).

use std::net::IpAddr;

use crake_proto::link::{Hello, Helper, VERSION, Via};

use crate::system::{Dns, File, Route};

/// The Hello for `via`, from what this system says.
pub fn discover(via: Via) -> Hello {
    let resolv = File::Resolved.read().or_else(|| File::ResolvConf.read());
    let dns = Dns::from_resolv_conf(&resolv.unwrap_or_default());
    let mut routes = Route::from_routes4(&File::Routes4.read().unwrap_or_default());
    routes.extend(Route::from_routes6(
        &File::Routes6.read().unwrap_or_default(),
    ));
    Hello {
        version: VERSION,
        helper: helper(),
        addresses: addresses(&via),
        gateways: gateways(&routes, &via),
        via,
        dns: dns.servers,
        domains: dns.domains,
    }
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

fn addresses(via: &Via) -> Vec<IpAddr> {
    match via {
        Via::Source { address } => vec![*address],
        Via::Device { name } => on_device(&name.0),
    }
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

    #[test]
    fn the_vpn_servers_route_is_its_gateway() {
        // A VM with FortiClient (2026-12-02's shape): the VPN's default on
        // eth0 with no router, the old default, a host route to the VPN
        // server through the old router, and the local network.
        let routes = [
            Route {
                device: eth0(),
                to: ip("0.0.0.0"),
                host: false,
                through_router: false,
            },
            Route {
                device: eth0(),
                to: ip("0.0.0.0"),
                host: false,
                through_router: true,
            },
            Route {
                device: eth0(),
                to: ip("192.0.2.80"),
                host: true,
                through_router: true,
            },
            Route {
                device: eth0(),
                to: ip("10.211.55.0"),
                host: false,
                through_router: false,
            },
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
            Route {
                device: Device("tun0".into()),
                to: ip("10.40.1.14"),
                host: true,
                through_router: true,
            },
            Route {
                device: eth0(),
                to: ip("2001:db8::50"),
                host: true,
                through_router: true,
            },
        ];
        let via = Via::Device {
            name: Device("tun0".into()),
        };
        assert_eq!(
            gateways(&routes, &via),
            ["2001:db8::50".parse::<IpAddr>().unwrap()]
        );
    }

    #[test]
    fn a_source_address_is_the_vpns_address() {
        let address: IpAddr = "172.20.104.252".parse().unwrap();
        let hello = discover(Via::Source { address });
        assert_eq!(hello.addresses, [address]);
        assert_eq!(hello.agrees(), Ok(()));
        assert_eq!(
            hello.helper,
            Helper(format!("crake-link {}", env!("CARGO_PKG_VERSION")))
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_devices_addresses_are_the_vpns() {
        let hello = discover(Via::Device {
            name: Device("lo".into()),
        });
        assert!(
            hello.addresses.contains(&"127.0.0.1".parse().unwrap()),
            "{:?}",
            hello.addresses
        );
    }
}
