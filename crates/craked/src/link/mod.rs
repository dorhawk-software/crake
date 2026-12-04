//! A tunnel that is another machine: Crake's own device on this computer,
//! and a helper (`crake-link`) where the company's VPN client runs, joined
//! by one stream (docs/engineering/another-machine.md). This is the engine
//! between the device and that stream (`relay`), the device on Linux and macOS
//! (`tun`) and its address (`address`); the manager runs it
//! (`manager/link.rs`).

pub mod address;
mod closing;
#[cfg(any(target_os = "macos", test))]
mod frame;
pub mod gate;
mod pipe;
mod relay;
mod reply;
pub mod said;
#[cfg(unix)]
pub mod stream;
mod syn;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod tun;

pub use relay::{Device, run};
