//! What craked needs from the operating system, one module per system:
//! routing, a tunnel's network setup, the system's DNS, the connection
//! table, DNS answers held until their addresses are routed, and a few
//! helpers (the machine's interfaces, sockets that take a tunnel's path,
//! openconnect's process, private files). Everything else in craked is
//! portable and reaches these by the same names on every system (lib.rs
//! re-exports the modules: `crate::routing`, `crate::net`, ...).

mod output;
pub use output::command_lines;

#[cfg(unix)]
pub mod children;
#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::*;

// Windows and macOS: craked's own DNS server, and whose a name is.
#[cfg(any(windows, target_os = "macos"))]
pub(crate) mod dns_links;
/// What craked's DNS server knows (for a test's diagnosis).
#[cfg(any(windows, target_os = "macos"))]
pub use dns_links::described as dns_links_described;
#[cfg(any(windows, target_os = "macos"))]
mod dns_server;

/// Whether the system has its own DNS back for a while (`stand_in`):
/// Linux only watches the system's answers, and never steps aside.
pub fn dns_given_back() -> bool {
    #[cfg(any(windows, target_os = "macos"))]
    return dns_links::given_back();
    #[cfg(target_os = "linux")]
    false
}

/// Where craked itself answers, for a link of its own: no tunnel's DNS.
#[cfg(any(windows, target_os = "macos"))]
const CRAKES_OWN: [std::net::IpAddr; 2] = [
    std::net::IpAddr::V4(crate::hush::ADDR),
    std::net::IpAddr::V4(crate::keep::ADDR),
];

/// The device and DNS servers craked's own DNS server asks about `name`
/// now, if a tunnel's (Linux: systemd-resolved does the asking).
pub fn linked_servers(name: &crate::added::Name) -> Option<LinkedServers> {
    #[cfg(any(windows, target_os = "macos"))]
    return dns_links::owner(name.as_str())
        .filter(|(_, addresses)| !addresses.iter().any(|a| CRAKES_OWN.contains(a)))
        .map(|(device, addresses)| LinkedServers { device, addresses });
    #[cfg(target_os = "linux")]
    {
        let _ = name;
        None
    }
}

/// A tunnel's link, as craked's own DNS server has it.
pub struct LinkedServers {
    // practices-allow types: the system's name for it ("utun4"), as `bind_device` takes it
    pub device: String,
    pub addresses: Vec<std::net::IpAddr>,
}

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;
