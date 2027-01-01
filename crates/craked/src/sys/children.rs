//! The programs craked starts for a tunnel (openconnect, openvpn, charon),
//! ended by the next craked if this one is killed. They run in groups of
//! their own (`own_group`), so nothing ends them with a craked that had no
//! time to: until 2026-12-31 a killed craked's openconnect ran on, signed in,
//! beside the one its tunnel was switched on with next (issue #34). On
//! Linux systemd ends them with the service; launchd doesn't.
//!
//! Each is written down as it starts, in a file of its own in craked's
//! state folder: its process id and when it began, and the same of the
//! craked that started it. Only a process that is still that very one is
//! ended, and only once that craked is gone: never one by its name, which
//! may be your own openconnect.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crake_os::Pid;
use serde::{Deserialize, Serialize};
use tokio::time::Instant;

use super::{Began, began, create_private, create_private_dir};

/// A process, told from a later one with the same id by when it began.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Process {
    pid: Pid,
    began: Began,
}

impl Process {
    fn running(pid: Pid) -> Option<Self> {
        began(pid).map(|began| Self { pid, began })
    }

    fn still_runs(&self) -> bool {
        began(self.pid).as_ref() == Some(&self.began)
    }

    fn signal(&self, signal: libc::c_int) {
        if self.still_runs() {
            let _ = crake_os::unix::signal(self.pid.0, signal);
        }
    }
}

/// What a file in the folder holds.
#[derive(Serialize, Deserialize)]
struct Started {
    program: Process,
    craked: Process,
}

struct Noted {
    file: PathBuf,
    started: Started,
}

/// A program left running gets this long to log off before it's killed.
const LOG_OFF: Duration = Duration::from_secs(5);
const POLL: Duration = Duration::from_millis(50);

fn folder(state: &Path) -> PathBuf {
    state.with_file_name("started")
}

/// Write down a program just started; `state` is craked's hosts file. One
/// that has ended already isn't.
pub fn note(state: &Path, pid: Pid) -> std::io::Result<()> {
    let (Some(program), Some(craked)) = (
        Process::running(pid),
        Process::running(Pid(std::process::id())),
    ) else {
        return Ok(());
    };
    let dir = folder(state);
    create_private_dir(&dir)?;
    for Noted { file, started } in read(&dir) {
        if !started.program.still_runs() {
            let _ = std::fs::remove_file(file);
        }
    }
    let file = create_private(&dir.join(format!("{}.json", pid.0)))?;
    Ok(serde_json::to_writer(file, &Started { program, craked })?)
}

/// End what a craked that is gone left running: asked to log off, then
/// killed. How many there were.
pub async fn end_left(state: &Path) -> usize {
    let mut left = Vec::new();
    for Noted { file, started } in read(&folder(state)) {
        if started.craked.still_runs() {
            continue;
        }
        let _ = std::fs::remove_file(file);
        if started.program.still_runs() {
            started.program.signal(libc::SIGTERM);
            left.push(started.program);
        }
    }
    let deadline = Instant::now() + LOG_OFF;
    while left.iter().any(Process::still_runs) && Instant::now() < deadline {
        tokio::time::sleep(POLL).await;
    }
    for program in &left {
        program.signal(libc::SIGKILL);
    }
    left.len()
}

/// Each file in the folder and what it holds. One cut short (craked killed
/// as it wrote it) is passed over.
fn read(dir: &Path) -> Vec<Noted> {
    let files = std::fs::read_dir(dir).into_iter().flatten().flatten();
    files
        .filter_map(|f| {
            let text = std::fs::read(f.path()).ok()?;
            let started = serde_json::from_slice(&text).ok()?;
            Some(Noted {
                file: f.path(),
                started,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::process::{Child, Command};

    fn sleeper() -> Child {
        let mut cmd = Command::new("sleep");
        cmd.arg("60").kill_on_drop(true);
        cmd.spawn().unwrap()
    }

    fn write(state: &Path, started: &Started) {
        let dir = folder(state);
        create_private_dir(&dir).unwrap();
        let file = create_private(&dir.join("1.json")).unwrap();
        serde_json::to_writer(file, started).unwrap();
    }

    /// Another process with the same id: it began at another time.
    fn gone(pid: Pid) -> Process {
        Process {
            pid,
            began: Began("long ago".into()),
        }
    }

    #[tokio::test]
    async fn only_the_very_process_a_gone_craked_started_is_ended() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("hosts.json");
        let mut child = sleeper();
        let pid = Pid(child.id().unwrap());
        let program = Process::running(pid).unwrap();
        let me = Pid(std::process::id());

        // This craked runs on: its programs are its own.
        note(&state, pid).unwrap();
        assert_eq!(end_left(&state).await, 0);
        // Its id went to another program since.
        let reused = Started {
            program: gone(pid),
            craked: gone(me),
        };
        write(&state, &reused);
        assert_eq!(end_left(&state).await, 0);
        assert!(child.try_wait().unwrap().is_none(), "left alone");

        let left = Started {
            program,
            craked: gone(me),
        };
        write(&state, &left);
        let (ended, status) = tokio::join!(end_left(&state), child.wait());
        assert_eq!(ended, 1);
        assert!(!status.unwrap().success());
        assert_eq!(end_left(&state).await, 0, "written off");
    }

    #[tokio::test]
    async fn what_has_ended_is_no_longer_noted() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("hosts.json");
        let mut first = sleeper();
        note(&state, Pid(first.id().unwrap())).unwrap();
        first.kill().await.unwrap();
        let second = sleeper();
        note(&state, Pid(second.id().unwrap())).unwrap();
        assert_eq!(read(&folder(&state)).len(), 1);
    }
}
