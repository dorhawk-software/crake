//! What craked takes of a link tunnel's helper, as each system can hand
//! it over (`OpenLink`).

/// A link tunnel's ends craked takes: the helper's stream (one end of a
/// socketpair) and the read end of docker's stderr.
#[cfg(unix)]
#[derive(Debug)]
pub struct LinkEnds {
    pub link: std::os::fd::OwnedFd,
    pub said: std::os::fd::OwnedFd,
}

/// Windows: the app's ends of docker's pipes (its stdin's write end, its
/// stdout's and stderr's read ends), kept open until craked has taken them
/// over (the call's answer), then closed.
#[cfg(windows)]
#[derive(Debug)]
pub struct LinkEnds {
    pub stdin: std::os::windows::io::OwnedHandle,
    pub stdout: std::os::windows::io::OwnedHandle,
    pub stderr: std::os::windows::io::OwnedHandle,
}

#[cfg(windows)]
impl LinkEnds {
    /// Each handle's value in this process, as craked asks for them.
    // practices-allow types: handles' values, as D-Bus carries them
    pub fn values(&self) -> (u64, u64, u64) {
        use std::os::windows::io::AsRawHandle;
        let value = |h: &dyn AsRawHandle| h.as_raw_handle().expose_provenance() as u64;
        (value(&self.stdin), value(&self.stdout), value(&self.stderr))
    }
}
