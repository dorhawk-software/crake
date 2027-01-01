//! Every unsafe call Crake makes (system calls, netlink, the Windows and
//! macOS APIs), each behind a safe function whose contract this crate
//! keeps itself, with its reasoning in a `// SAFETY:` comment. The rest of
//! Crake forbids `unsafe` (`#![forbid(unsafe_code)]` in each crate, and
//! .practices/bin/check-unsafe), so a review of what could break memory safety
//! is a review of this crate.

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(all(target_os = "macos", feature = "test-loopback"))]
#[path = "../tests/support/loopback.rs"]
pub mod loopback;
#[cfg(target_os = "macos")]
pub mod macos;
pub mod neighbour;
#[cfg(unix)]
pub mod unix;
#[cfg(windows)]
pub mod windows;

/// A process's id, as the system gives it. It goes to another process once
/// this one has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pid(pub u32);
