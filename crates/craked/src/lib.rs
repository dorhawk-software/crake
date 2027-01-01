// Unsafe code lives in crake-os alone.
#![forbid(unsafe_code)]
pub mod added;
pub mod auth;
pub mod config;
pub mod dbus;
pub mod dns;
pub mod dns_ask;
pub mod dns_tcp;
pub mod flows;
pub mod hook_server;
pub mod host_names;
pub mod hosts;
pub mod hush;
pub mod info;
pub mod ipsec;
pub mod keep;
pub mod link;
pub mod log;
pub mod looks;
pub mod manager;
pub mod networks;
pub mod openvpn;
pub mod own;
pub mod own_log;
pub mod packet;
pub mod pattern;
pub mod plan;
pub mod policy;
pub mod probe;
#[cfg(test)]
mod protection;
pub mod service_log;
pub mod settings;
pub mod stand_in;
pub mod stars;
pub mod sys;
pub mod traffic;
pub mod units;

// The system-specific modules, by their portable names.
pub use sys::{conntrack, dns_queue, net, resolved, routing, syn_queue};
