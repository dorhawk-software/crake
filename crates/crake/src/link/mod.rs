//! A tunnel through another machine, the app's side
//! (docs/engineering/another-machine.md). craked can't run docker (its
//! service keeps it from Docker's socket), so the app starts the helper,
//! as the person, and hands craked the helper's stdin and stdout
//! (`OpenLink`: on Unix one end of a socketpair as a descriptor, on Windows
//! the pipes' handles, which craked takes over); craked reads and writes
//! them itself.

mod ends;
pub mod image;
mod place;
mod restarts;
pub mod ssh;
pub mod start;
mod tar;
pub use ends::LinkEnds;
pub use place::{Place, docker_args, image};
pub use start::{off, on};

/// docker, as the person runs it: on Windows without a console window of
/// its own popping up.
fn docker() -> std::process::Command {
    let mut docker = std::process::Command::new("docker");
    crate::sys::no_console(&mut docker);
    docker
}
