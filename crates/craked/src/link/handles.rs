//! The stream to a helper on Windows, as craked receives it from the app:
//! the handles of docker's stdin and stdout (and stderr, for why a link
//! ended), taken over from the app's process, whose id D-Bus vouched for
//! (crake-os's `handles`): Windows' loopback D-Bus can't pass them as Unix
//! passes descriptors. An anonymous pipe has no overlapped I/O, so tokio
//! reads and writes it on its blocking threads (`tokio::fs::File`).

use std::fs::File;

use anyhow::{Context, Result};
use tokio::io::{AsyncRead, AsyncWrite};

use super::said::Said;

/// The app's ends of the helper's pipes: handles' values in its process.
pub struct Ends {
    // practices-allow types: a process's id, as D-Bus gives it
    pub pid: u32,
    // practices-allow types: a handle's value in the app, as D-Bus carries it
    pub stdin: u64,
    // practices-allow types: a handle's value in the app, as D-Bus carries it
    pub stdout: u64,
    // practices-allow types: a handle's value in the app, as D-Bus carries it
    pub stderr: u64,
}

impl Ends {
    /// The ends the app in `pid` named: stdin's, stdout's and stderr's.
    pub fn of(
        // practices-allow types: a process's id, as D-Bus gives it
        pid: u32,
        (stdin, stdout, stderr): (u64, u64, u64),
    ) -> Self {
        Self {
            pid,
            stdin,
            stdout,
            stderr,
        }
    }

    /// The helper's stdin and stdout, as one stream.
    pub fn stream(&self) -> Result<impl AsyncRead + AsyncWrite + Send + Unpin + 'static> {
        let to = take(self.pid, self.stdin)?;
        let from = take(self.pid, self.stdout)?;
        Ok(tokio::io::join(
            tokio::fs::File::from_std(from),
            tokio::fs::File::from_std(to),
        ))
    }

    /// docker's stderr, listened to.
    pub fn said(&self) -> Result<Said> {
        Ok(Said::listen(tokio::fs::File::from_std(take(
            self.pid,
            self.stderr,
        )?)))
    }
}

fn take(
    // practices-allow types: a process's id, as D-Bus gives it
    pid: u32,
    // practices-allow types: a handle's value in the app, as D-Bus carries it
    handle: u64,
) -> Result<File> {
    let taken = crake_os::windows::handles::take_from(pid, handle)
        .context("Crake couldn\u{2019}t take the app\u{2019}s end of the link")?;
    Ok(File::from(taken))
}
