//! New tunnel's read-only look at a machine ssh reaches, before the
//! tunnel is added (design/proposals/another-machine-vm.html): what system
//! it runs (`uname -s`, `/etc/os-release`), nothing copied, nothing
//! changed. When ssh turns Crake away, its own words say why, and each
//! reason has its own sentence: a refused key, a machine ssh hasn't met, a
//! key that changed, no ssh server, no answer.

use std::path::Path;
use std::process::{Command, Stdio};

use super::place::Host;
use super::ssh::Remote;
use super::ssh_hosts::Resolved;

/// What a look runs there: the kernel's name, then the system's own
/// description of itself.
const SCRIPT: &str = "uname -s; cat /etc/os-release 2>/dev/null";

/// What `uname -s` says on Linux.
const LINUX: &str = "Linux";

/// The port ssh uses unless the settings say another.
const SSH_PORT: u16 = 22;

/// A machine's look: its address as ssh resolves it, and what it said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Looked {
    pub address: Address,
    /// How ssh's known hosts name it (`[address]:port` off port 22), for
    /// `ssh-keygen -R`.
    pub known_as: Address,
    pub answer: Answer,
}

/// An address as ssh resolves a host: numbers or a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address(pub String);

/// What the machine said, or why ssh couldn't ask it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// It runs Linux: "Ubuntu 24.04", or "Linux" when it doesn't say more.
    Linux(System),
    /// It runs something else: "macOS", "Windows", "FreeBSD".
    NotLinux(System),
    Refused(Refusal),
}

/// A system's name, as a person reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct System(pub String);

/// Why ssh couldn't ask the machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// It turned the key down: ssh's words ("Permission denied (publickey).").
    Key(Said),
    /// ssh hasn't met it, and asks to trust it (only in a terminal).
    Unknown,
    /// Its key isn't the one ssh saw there before.
    Changed,
    /// Nothing listens for ssh there.
    Closed,
    /// No answer in time, or no way there.
    Quiet,
    /// Anything else, in ssh's words.
    Other(Said),
}

/// A line ssh said, as it said it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said(pub String);

/// Look at `host` with `program` (ssh): where it is, and what it runs.
pub fn look(program: &Path, host: &Host) -> Looked {
    let resolved = resolved(program, host);
    let address = Address(if resolved.host_name.is_empty() {
        host.0.clone()
    } else {
        resolved.host_name.clone()
    });
    let known_as = if resolved.port.0 == 0 || resolved.port.0 == SSH_PORT {
        address.clone()
    } else {
        Address(format!("[{}]:{}", address.0, resolved.port.0))
    };
    let remote = Remote {
        program,
        host: &host.0,
    };
    let answer = match remote
        .command()
        .arg(SCRIPT)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
    {
        Ok(done) => answer(
            done.status.success(),
            &String::from_utf8_lossy(&done.stdout),
            &String::from_utf8_lossy(&done.stderr),
        ),
        Err(e) => Answer::Refused(Refusal::Other(Said(e.to_string()))),
    };
    Looked {
        address,
        known_as,
        answer,
    }
}

/// `host` as `ssh -G` resolves it; nothing when ssh can't say.
fn resolved(program: &Path, host: &Host) -> Resolved {
    let mut ssh = Command::new(program);
    crate::sys::no_console(&mut ssh);
    ssh.arg("-G")
        .arg(&host.0)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| Resolved::read(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

/// What the look's output says: the system, or why ssh couldn't ask.
// practices-allow types: what ssh printed, as it printed it
fn answer(ran: bool, out: &str, err: &str) -> Answer {
    if !ran {
        return Answer::Refused(refusal(err)).not_linux_if(err);
    }
    let mut lines = out.lines().map(str::trim);
    let kernel = lines.next().unwrap_or_default();
    // practices-allow types: what uname -s printed, against Linux's own word
    if kernel != LINUX {
        return Answer::NotLinux(System(system_named(kernel)));
    }
    Answer::Linux(System(
        distribution(lines).unwrap_or_else(|| LINUX.to_owned()),
    ))
}

impl Answer {
    /// Windows' ssh runs `uname` in its own shell, which doesn't know it.
    // practices-allow types: what ssh printed, as it printed it
    fn not_linux_if(self, err: &str) -> Self {
        if err.contains("is not recognized") {
            return Self::NotLinux(System("Windows".to_owned()));
        }
        self
    }
}

/// Why ssh turned Crake away, from what it said (all its lines: the
/// reason a key changed comes before its last).
// practices-allow types: what ssh printed, as it printed it
fn refusal(err: &str) -> Refusal {
    let last = Said(
        err.trim()
            .lines()
            .last()
            .unwrap_or_default()
            .trim()
            .to_owned(),
    );
    if err.contains("REMOTE HOST IDENTIFICATION HAS CHANGED") {
        Refusal::Changed
    } else if err.contains("Host key verification failed") {
        Refusal::Unknown
    } else if err.contains("Permission denied") {
        Refusal::Key(last)
    } else if err.contains("Connection refused") {
        Refusal::Closed
    } else if ["timed out", "No route to host", "Network is unreachable"]
        .iter()
        .any(|w| err.contains(w))
    {
        Refusal::Quiet
    } else {
        Refusal::Other(last)
    }
}

/// A kernel's name as a person knows the system.
// practices-allow types: what uname -s printed
fn system_named(kernel: &str) -> String {
    match kernel {
        // practices-allow types: uname -s's word for macOS
        "Darwin" => "macOS".to_owned(),
        "" => "an unknown system".to_owned(),
        other => other.to_owned(),
    }
}

/// "Ubuntu 24.04" from os-release's NAME and VERSION_ID.
fn distribution<'a>(lines: impl Iterator<Item = &'a str>) -> Option<String> {
    let (mut name, mut version) = (None, None);
    for line in lines {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim_matches('"').to_owned();
        match key {
            // practices-allow types: os-release's own keys
            "NAME" => name = Some(value),
            // practices-allow types: os-release's own keys
            "VERSION_ID" => version = Some(value),
            _ => {}
        }
    }
    let name = name?;
    Some(match version {
        Some(v) => format!("{name} {v}"),
        None => name,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_says_its_distribution() {
        let out =
            "Linux\nPRETTY_NAME=\"Ubuntu 24.04.1 LTS\"\nNAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\n";
        assert_eq!(
            answer(true, out, ""),
            Answer::Linux(System("Ubuntu 24.04".into()))
        );
        assert_eq!(
            answer(true, "Linux\n", ""),
            Answer::Linux(System("Linux".into()))
        );
    }

    #[test]
    fn another_system_is_named() {
        assert_eq!(
            answer(true, "Darwin\n", ""),
            Answer::NotLinux(System("macOS".into()))
        );
        assert_eq!(
            answer(
                false,
                "",
                "'uname' is not recognized as an internal or external command,\n"
            ),
            Answer::NotLinux(System("Windows".into()))
        );
    }

    #[test]
    fn each_refusal_is_told_by_ssh_s_words() {
        // practices-allow types: ssh's stderr, as the tests give it
        let refused = |err: &str| match answer(false, "", err) {
            Answer::Refused(r) => r,
            other => panic!("{other:?}"),
        };
        assert_eq!(
            refused("dev@192.0.2.11: Permission denied (publickey).\n"),
            Refusal::Key(Said(
                "dev@192.0.2.11: Permission denied (publickey).".into()
            ))
        );
        assert_eq!(refused("Host key verification failed.\n"), Refusal::Unknown);
        assert_eq!(
            refused(
                "@@@@@\n@    WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!     @\n@@@@@\nHost key verification failed.\n"
            ),
            Refusal::Changed
        );
        assert_eq!(
            refused("ssh: connect to host 192.0.2.11 port 22: Connection refused\n"),
            Refusal::Closed
        );
        assert_eq!(
            refused("ssh: connect to host 192.0.2.11 port 22: Operation timed out\n"),
            Refusal::Quiet
        );
        assert_eq!(
            refused("ssh: connect to host 192.0.2.11 port 22: No route to host\n"),
            Refusal::Quiet
        );
        assert_eq!(
            refused("ssh: Could not resolve hostname acme-box: nodename nor servname provided\n"),
            Refusal::Other(Said(
                "ssh: Could not resolve hostname acme-box: nodename nor servname provided".into()
            ))
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_look_runs_through_ssh_and_names_the_known_host_off_port_22() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let fake = dir.path().join("ssh");
        std::fs::write(
            &fake,
            "#!/bin/sh\nif [ \"$1\" = -G ]; then echo 'hostname 192.0.2.11'; echo 'port 2222'; exit 0; fi\n\
             echo Linux; echo 'NAME=\"Debian GNU/Linux\"'; echo 'VERSION_ID=\"13\"'\n",
        )
        .unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let looked = look(&fake, &Host("acme-box".into()));
        assert_eq!(looked.address, Address("192.0.2.11".into()));
        assert_eq!(looked.known_as, Address("[192.0.2.11]:2222".into()));
        assert_eq!(
            looked.answer,
            Answer::Linux(System("Debian GNU/Linux 13".into()))
        );
    }
}
