//! The stream to a helper, as craked receives it from the app: a
//! descriptor passed over D-Bus (`OpenLink`), one end of a socketpair whose
//! other end is the helper's stdin and stdout; and the read end of docker's
//! stderr, for why a link ended.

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

/// The read end of docker's stderr the app passed, listened to.
pub fn said_from_descriptor(fd: OwnedFd) -> Result<super::said::Said> {
    let pipe = tokio::net::unix::pipe::Receiver::from_owned_fd(fd)
        .context("What started the helper says came on something that isn\u{2019}t a pipe")?;
    Ok(super::said::Said::listen(pipe))
}
