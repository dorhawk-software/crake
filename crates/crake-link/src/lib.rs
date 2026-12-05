#![forbid(unsafe_code)]
//! The link to another machine, both ends of it.
//!
//! `crake-link` runs where a company's VPN client runs (a container, a
//! virtual machine), keeps to that VPN (its device, or its address) and
//! opens connections there for this computer: [`serve`]. craked, on this
//! computer, holds the other end: [`Session`]. Between them one byte stream
//! (`docker run -i`, `ssh -T`), multiplexed by yamux, one stream per flow;
//! what is said on it: `crake_proto::link`. The plan:
//! docs/engineering/another-machine.md.

mod bind;
mod flow;
pub mod frames;
pub mod hello;
mod serve;
mod session;
pub mod sign_in;
mod system;

use crake_proto::link::LinkError;

pub use flow::NO_ANSWER_AFTER;
pub use serve::serve;
pub use session::{Flow, Session, Started, Stream};

/// What went wrong on the link, in a sentence.
#[derive(Debug)]
pub enum Error {
    /// Reading or writing failed.
    Io(std::io::Error),
    /// The other end said something this end can't take.
    Link(LinkError),
    /// The stream the link runs on broke.
    Session(yamux::ConnectionError),
    /// The VPN inside has no address of the family asked for.
    NoAddress { family: Family },
    /// Binding to a device, asked of a system that can't.
    LinuxOnly,
    /// The helper ended the link before it said Hello.
    NoHello,
    /// The link ended.
    Ended,
}

/// An address family, as a sentence names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    V4,
    V6,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "The link couldn't read or write: {e}."),
            Self::Link(e) => e.fmt(f),
            Self::Session(e) => write!(f, "The link to the other machine broke: {e}."),
            Self::NoAddress { family: Family::V4 } => {
                f.write_str("The VPN inside has no IPv4 address.")
            }
            Self::NoAddress { family: Family::V6 } => {
                f.write_str("The VPN inside has no IPv6 address.")
            }
            Self::LinuxOnly => f.write_str("crake-link keeps to a device only on Linux."),
            Self::NoHello => {
                f.write_str("The other machine ended the link before it said what it is.")
            }
            Self::Ended => f.write_str("The link to the other machine ended."),
        }
    }
}

impl std::error::Error for Error {}
