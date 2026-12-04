//! A tunnel that is another machine: Crake's own device on this computer,
//! and a helper (`crake-link`) where the company's VPN client runs, joined
//! by one stream (docs/engineering/another-machine.md). This is the engine
//! between the device and that stream; the device itself and the tunnel
//! kind come in later slices.

mod closing;
pub mod gate;
mod pipe;
mod relay;
mod reply;
mod syn;

pub use relay::{Device, run};
