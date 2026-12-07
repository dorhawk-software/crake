//! The IP Helper API, as craked uses it (moved here from craked, its
//! unsafe calls with it): a tunnel's interface by name (its
//! alias, `crake-<name>`, as craked names each tunnel's adapter), its
//! address and MTU, and routes on it, IPv4 and IPv6.
//!
//! A tap-windows6 adapter (openconnect's since 2026-12-02, OpenVPN's
//! without offload) is Ethernet to Windows: it asks a neighbour for each
//! next hop. The driver answers ARP for every IPv4 address (openconnect
//! sets its network and mask to 0.0.0.0 for that), but neighbour
//! discovery only for `fe80::8`. So on it IPv6 routes go via `fe80::8`
//! and its IPv6 address takes no prefix on the link, as OpenVPN does;
//! until then an IPv6 host routed there never answered (CI's Windows
//! scenario "an IPv6 name is routed before its first packet").
//! openvpn, unlike openconnect, gives the driver its own subnet, which
//! is then all it answers ARP for: an IPv4 route outside that subnet goes
//! through a neighbour inside it (`crate::neighbour`; the user's Windows
//! VM, 2026-12-06: until then such a host timed out).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use std::io::{Error, Result};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    ConvertInterfaceAliasToLuid, ConvertInterfaceLuidToIndex, CreateIpForwardEntry2,
    CreateUnicastIpAddressEntry, DeleteIpForwardEntry2, FreeMibTable, GetBestRoute2, GetIfEntry2,
    GetIpInterfaceEntry, GetUnicastIpAddressTable, InitializeIpForwardEntry,
    InitializeIpInterfaceEntry, InitializeUnicastIpAddressEntry, MIB_IF_ROW2, MIB_IPFORWARD_ROW2,
    MIB_IPINTERFACE_ROW, MIB_UNICASTIPADDRESS_ROW, MIB_UNICASTIPADDRESS_TABLE, SetIpInterfaceEntry,
};
use windows_sys::Win32::NetworkManagement::Ndis::NET_LUID_LH;
use windows_sys::Win32::Networking::WinSock::{
    AF_INET, AF_INET6, IN_ADDR, IN_ADDR_0, IN6_ADDR, IN6_ADDR_0, IpDadStatePreferred, SOCKADDR_IN,
    SOCKADDR_IN6, SOCKADDR_INET,
};

const ERROR_NOT_FOUND: u32 = 1168;
/// A host's prefix: all of its address.
const V4_BITS: u8 = 32;
const V6_BITS: u8 = 128;
const ERROR_OBJECT_ALREADY_EXISTS: u32 = 5010;
/// The one IPv6 neighbour tap-windows6 answers for (its `txpath.c`).
// literal: tap-windows6's fixed router address
const TAP_ROUTER: Ipv6Addr = Ipv6Addr::new(0xfe80, 0, 0, 0, 0, 0, 0, 8);
/// How tap-windows6's adapters describe themselves ("TAP-Windows Adapter
/// V9", OpenVPN Connect's "... V9 for OpenVPN Connect").
const TAP_DESCRIPTION: &str = "TAP-Windows Adapter";

/// Whether the interface is a tap-windows6 adapter (one gone: no).
fn is_tap(luid: NET_LUID_LH) -> bool {
    // SAFETY: zeroed, the LUID set, then filled by Windows; only read after.
    let (err, row) = unsafe {
        let mut row: MIB_IF_ROW2 = std::mem::zeroed();
        row.InterfaceLuid = luid;
        (GetIfEntry2(&raw mut row), row)
    };
    let len = row
        .Description
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(row.Description.len());
    err == 0 && String::from_utf16_lossy(&row.Description[..len]).starts_with(TAP_DESCRIPTION)
}

/// The next hop for `dest` on the interface: on the link, or on a
/// tap-windows6 adapter its router for IPv6, and for IPv4 outside the
/// adapter's subnet a neighbour inside it.
fn next_hop(luid: NET_LUID_LH, dest: IpAddr) -> IpAddr {
    if !is_tap(luid) {
        return unspecified(dest);
    }
    match dest {
        IpAddr::V6(_) => TAP_ROUTER.into(),
        // SAFETY: a LUID is a u64 in all its views.
        IpAddr::V4(dest) => v4_address(unsafe { luid.Value })
            .and_then(|on_link| on_link.tap_next_hop(dest))
            .map_or(Ipv4Addr::UNSPECIFIED.into(), IpAddr::V4),
    }
}

/// The IPv4 address of the interface whose LUID is `luid`, with its subnet.
// practices-allow types: Windows' own interface LUID, as its tables hold it
fn v4_address(luid: u64) -> Option<crate::neighbour::OnLink> {
    let mut table: *mut MIB_UNICASTIPADDRESS_TABLE = std::ptr::null_mut();
    // SAFETY: Windows allocates the table, with NumEntries rows; they're
    // read (each LUID as its u64), then the table is freed.
    unsafe {
        if GetUnicastIpAddressTable(AF_INET, &raw mut table) != 0 {
            return None;
        }
        let rows = std::slice::from_raw_parts(
            (*table).Table.as_ptr(),
            usize::try_from((*table).NumEntries).expect("a u32 fits a usize on Windows"),
        );
        let found = crate::neighbour::OnLink::tunnels(
            rows.iter()
                .filter(|r| r.InterfaceLuid.Value == luid)
                // AF_INET: each row's address is IPv4.
                .map(|r| crate::neighbour::OnLink {
                    own: Ipv4Addr::from(r.Address.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes()),
                    prefix_bits: r.OnLinkPrefixLength,
                }),
        );
        FreeMibTable(table.cast());
        found
    }
}

/// An interface, by its alias.
pub fn luid(alias: &str) -> Result<NET_LUID_LH> {
    let wide: Vec<u16> = alias.encode_utf16().chain([0]).collect();
    // SAFETY: a plain C union, all zero is valid; `wide` is NUL-terminated.
    let mut luid: NET_LUID_LH = unsafe { std::mem::zeroed() };
    let err = unsafe { ConvertInterfaceAliasToLuid(wide.as_ptr(), &raw mut luid) };
    if err != 0 {
        return Err(Error::other(format!(
            "no interface {alias} ({})",
            os_error(err)
        )));
    }
    Ok(luid)
}

/// An interface's index, by its alias.
pub fn index(alias: &str) -> Result<u32> {
    index_of(luid(alias)?).map_err(|e| Error::other(format!("{alias}: {e}")))
}

/// An interface's index, by its LUID.
pub fn index_of(luid: NET_LUID_LH) -> Result<u32> {
    let mut index = 0;
    // SAFETY: a LUID from Windows, an out pointer for the call.
    let err = unsafe { ConvertInterfaceLuidToIndex(&raw const luid, &raw mut index) };
    if err != 0 {
        return Err(Error::other(format!("no index ({})", os_error(err))));
    }
    Ok(index)
}

fn sockaddr(addr: IpAddr) -> SOCKADDR_INET {
    match addr {
        IpAddr::V4(a) => SOCKADDR_INET {
            Ipv4: SOCKADDR_IN {
                sin_family: AF_INET,
                sin_port: 0,
                sin_addr: IN_ADDR {
                    S_un: IN_ADDR_0 {
                        S_addr: u32::from_ne_bytes(a.octets()),
                    },
                },
                sin_zero: Default::default(),
            },
        },
        // SAFETY: a plain C struct, all zero is valid (no scope, no flow).
        IpAddr::V6(a) => SOCKADDR_INET {
            Ipv6: SOCKADDR_IN6 {
                sin6_family: AF_INET6,
                sin6_addr: IN6_ADDR {
                    u: IN6_ADDR_0 { Byte: a.octets() },
                },
                ..unsafe { std::mem::zeroed() }
            },
        },
    }
}

/// The address in a socket address Windows filled in.
fn address_of(sa: &SOCKADDR_INET) -> IpAddr {
    // SAFETY: the family says which member it is.
    unsafe {
        if sa.si_family == AF_INET6 {
            IpAddr::V6(Ipv6Addr::from(sa.Ipv6.sin6_addr.u.Byte))
        } else {
            IpAddr::V4(Ipv4Addr::from(sa.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes()))
        }
    }
}

/// The unspecified address of `addr`'s family: a default route's
/// destination, or "on the link" as a next hop.
fn unspecified(addr: IpAddr) -> IpAddr {
    match addr {
        IpAddr::V4(_) => Ipv4Addr::UNSPECIFIED.into(),
        IpAddr::V6(_) => Ipv6Addr::UNSPECIFIED.into(),
    }
}

/// `addr/prefix` on the interface.
pub fn set_address(luid: NET_LUID_LH, addr: IpAddr, prefix: u8) -> Result<()> {
    // On tap-windows6 nothing of IPv6 is on the link (`TAP_ROUTER`).
    let prefix = if addr.is_ipv6() && is_tap(luid) {
        V6_BITS
    } else {
        prefix
    };
    // SAFETY: the row is initialized by Windows, then filled; the calls
    // only read it.
    let err = unsafe {
        let mut row: MIB_UNICASTIPADDRESS_ROW = std::mem::zeroed();
        InitializeUnicastIpAddressEntry(&raw mut row);
        row.InterfaceLuid = luid;
        row.Address = sockaddr(addr);
        row.OnLinkPrefixLength = prefix;
        // Usable at once: a tunnel's address has no one to clash with on
        // its link, and duplicate address detection would keep it
        // tentative for a moment (a probe right after would fail).
        row.DadState = IpDadStatePreferred;
        CreateUnicastIpAddressEntry(&raw const row)
    };
    match err {
        0 | ERROR_OBJECT_ALREADY_EXISTS => Ok(()),
        e => Err(Error::other(format!(
            "setting {addr}/{prefix}: {}",
            os_error(e)
        ))),
    }
}

/// The interface's MTU for one family (IPv6: when the interface has it).
pub fn set_mtu(luid: NET_LUID_LH, mtu: u32, v6: bool) -> Result<()> {
    // SAFETY: as `set_address`; the row is read back first.
    let err = unsafe {
        let mut row: MIB_IPINTERFACE_ROW = std::mem::zeroed();
        InitializeIpInterfaceEntry(&raw mut row);
        row.Family = if v6 { AF_INET6 } else { AF_INET };
        row.InterfaceLuid = luid;
        let got = GetIpInterfaceEntry(&raw mut row);
        if got != 0 {
            got
        } else {
            row.NlMtu = mtu;
            // Windows refuses an IPv4 row with a site prefix length.
            if !v6 {
                row.SitePrefixLength = 0;
            }
            SetIpInterfaceEntry(&raw mut row)
        }
    };
    match err {
        0 => Ok(()),
        e => Err(Error::other(format!(
            "setting the MTU to {mtu}: {}",
            os_error(e)
        ))),
    }
}

/// A route: `dest/prefix` out of the interface, to `via` (unspecified: on
/// the link, as a tunnel carries it).
#[derive(Clone, Copy)]
pub struct Route {
    pub luid: NET_LUID_LH,
    pub dest: IpAddr,
    pub prefix: u8,
    pub via: IpAddr,
}

fn route(luid: NET_LUID_LH, dest: IpAddr, prefix: u8, metric: u32) -> MIB_IPFORWARD_ROW2 {
    row(
        Route {
            luid,
            dest,
            prefix,
            via: next_hop(luid, dest),
        },
        metric,
    )
}

fn row(r: Route, metric: u32) -> MIB_IPFORWARD_ROW2 {
    // SAFETY: initialized by Windows, then filled.
    unsafe {
        let mut row: MIB_IPFORWARD_ROW2 = std::mem::zeroed();
        InitializeIpForwardEntry(&raw mut row);
        row.InterfaceLuid = r.luid;
        row.DestinationPrefix.Prefix = sockaddr(r.dest);
        row.DestinationPrefix.PrefixLength = r.prefix;
        row.NextHop = sockaddr(r.via);
        row.Metric = metric;
        row
    }
}

/// The way Windows sends to `dest` now: its route's interface, next hop
/// and prefix length (with `dest` as the destination).
pub fn best_route(dest: IpAddr) -> Result<(Route, u8)> {
    let to = sockaddr(dest);
    // SAFETY: zeroed out values Windows fills; `to` is only read.
    let (err, best) = unsafe {
        let mut best: MIB_IPFORWARD_ROW2 = std::mem::zeroed();
        let mut source: SOCKADDR_INET = std::mem::zeroed();
        let err = GetBestRoute2(
            std::ptr::null(),
            0,
            std::ptr::null(),
            &raw const to,
            0,
            &raw mut best,
            &raw mut source,
        );
        (err, best)
    };
    if err != 0 {
        return Err(Error::other(format!(
            "no route to {dest} ({})",
            os_error(err)
        )));
    }
    Ok((
        Route {
            luid: best.InterfaceLuid,
            dest,
            prefix: if dest.is_ipv4() { V4_BITS } else { V6_BITS },
            via: address_of(&best.NextHop),
        },
        best.DestinationPrefix.PrefixLength,
    ))
}

/// Add a route (already there: fine).
pub fn add(r: Route) -> Result<()> {
    let row = row(r, 0);
    // SAFETY: a filled row, only read.
    match unsafe { CreateIpForwardEntry2(&raw const row) } {
        0 | ERROR_OBJECT_ALREADY_EXISTS => Ok(()),
        e => Err(Error::other(format!(
            "routing {}/{}: {}",
            r.dest,
            r.prefix,
            os_error(e)
        ))),
    }
}

/// Remove a route (gone already: fine).
pub fn delete(r: Route) -> Result<()> {
    let row = row(r, 0);
    // SAFETY: a filled row, only read.
    match unsafe { DeleteIpForwardEntry2(&raw const row) } {
        0 | ERROR_NOT_FOUND => Ok(()),
        e => Err(Error::other(format!(
            "removing the route to {}/{}: {}",
            r.dest,
            r.prefix,
            os_error(e)
        ))),
    }
}

/// `dest/prefix` through the interface (already there: fine).
pub fn add_route(luid: NET_LUID_LH, dest: IpAddr, prefix: u8) -> Result<()> {
    add_route_metric(luid, dest, prefix, 0)
}

/// The same with a route metric (higher: chosen only when nothing better).
pub fn add_route_metric(luid: NET_LUID_LH, dest: IpAddr, prefix: u8, metric: u32) -> Result<()> {
    let row = route(luid, dest, prefix, metric);
    // SAFETY: a filled row, only read.
    match unsafe { CreateIpForwardEntry2(&raw const row) } {
        0 | ERROR_OBJECT_ALREADY_EXISTS => Ok(()),
        e => Err(Error::other(format!(
            "routing {dest}/{prefix}: {}",
            os_error(e)
        ))),
    }
}

/// Remove `dest/prefix` from the interface (gone already: fine).
pub fn delete_route(luid: NET_LUID_LH, dest: IpAddr, prefix: u8) -> Result<()> {
    let row = route(luid, dest, prefix, 0);
    // SAFETY: a filled row, only read.
    match unsafe { DeleteIpForwardEntry2(&raw const row) } {
        0 | ERROR_NOT_FOUND => Ok(()),
        e => Err(Error::other(format!(
            "removing the route to {dest}/{prefix}: {}",
            os_error(e)
        ))),
    }
}

fn os_error(code: u32) -> std::io::Error {
    std::io::Error::from_raw_os_error(code as i32)
}
