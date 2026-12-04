//! The stream to a helper, as craked receives it from the app: a
//! descriptor passed over D-Bus (`OpenLink`), one end of a socketpair whose
//! other end is the helper's stdin and stdout.

use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;

use anyhow::{Context, Result};

/// The descriptor the app passed, as a stream tokio drives.
pub fn from_descriptor(fd: OwnedFd) -> Result<tokio::net::UnixStream> {
    let stream = UnixStream::from(fd);
    stream
        .set_nonblocking(true)
        .context("The stream to the other machine isn\u{2019}t a socket")?;
    tokio::net::UnixStream::from_std(stream)
        .context("The stream to the other machine isn\u{2019}t a socket")
}
