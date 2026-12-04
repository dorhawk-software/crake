//! A link tunnel's helper on a machine reached over ssh, as the person:
//! their ssh config, keys and agent, never a password (BatchMode: the app
//! has no terminal to ask in). The static helper is copied there once per
//! version, for that machine's kind (`uname -m`), into
//! `~/.cache/crake-link`, and run with `ssh -T` as the link, keeping to
//! the VPN's device there or, with none named, to the address the
//! machine's default route leaves from (`--source auto`: FortiClient in a
//! VM makes no device). A VM restarts its VPN on its own; nothing here
//! follows that, as `docker events` does for a container.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crake_proto::link::Device;

/// How long ssh waits for a machine that doesn't answer: a VM that is
/// off, or an address gone stale (design/proposals/another-machine-vm.html).
const CONNECT_WAIT: &str = "ConnectTimeout=10";

/// Where the helper is kept there, from the home folder (where ssh runs
/// what it's given).
const FOLDER: &str = ".cache/crake-link";

/// A machine reached with `program` (ssh) as `host`.
pub struct Remote<'a> {
    pub program: &'a Path,
    // practices-allow types: an ssh host, as the person's ssh config names it
    pub host: &'a str,
}

impl Remote<'_> {
    /// ssh's options for Crake's use: no terminal, no password asked, a
    /// machine gone noticed within half a minute, one that doesn't answer
    /// given up on after 10 seconds.
    // practices-allow types: a command line, as a process takes it
    fn options(&self) -> Vec<String> {
        [
            "-T",
            "-o",
            "BatchMode=yes",
            "-o",
            "ServerAliveInterval=10",
            "-o",
            "ServerAliveCountMax=3",
            "-o",
            CONNECT_WAIT,
            self.host,
        ]
        .map(str::to_owned)
        .to_vec()
    }

    /// ssh, without a console window of its own on Windows.
    pub fn command(&self) -> Command {
        let mut ssh = Command::new(self.program);
        crate::sys::no_console(&mut ssh);
        ssh.args(self.options());
        ssh
    }

    /// The helper is there, copied from what `helper_for` finds for that
    /// machine's kind if it wasn't: its path there.
    pub fn ensure(
        &self,
        helper_for: impl FnOnce(&str) -> Option<PathBuf>,
    ) -> Result<String, String> {
        let path = remote_path();
        let looked = self.run(
            &format!("uname -m; if test -x {path}; then echo here; fi"),
            None,
        )?;
        let mut lines = looked.lines().map(str::trim);
        let arch = super::image::rust_arch(lines.next().unwrap_or_default()).to_owned();
        if lines.next() == Some("here") {
            return Ok(path);
        }
        let helper = helper_for(&arch).ok_or_else(|| super::image::not_installed(&arch))?;
        let bytes = std::fs::read(&helper)
            .map_err(|e| format!("Crake couldn\u{2019}t read {}: {e}", helper.display()))?;
        self.run(
            &format!(
                "mkdir -p {FOLDER} && cat > {path}.part && chmod 755 {path}.part && \
                 mv {path}.part {path}"
            ),
            Some(&bytes),
        )?;
        Ok(path)
    }

    /// The helper's command line there, after ssh's own.
    pub fn helper_args(
        path: &str,
        device: Option<&Device>,
        // practices-allow types: a command line, as a process takes it
    ) -> Vec<String> {
        let mut args = vec![path.to_owned()];
        match device {
            Some(device) => args.extend(["--device".to_owned(), device.0.clone()]),
            None => args.extend(["--source".to_owned(), "auto".to_owned()]),
        }
        args
    }

    /// `script` run there, fed `input`: what it printed, or why it
    /// couldn't run.
    fn run(
        &self,
        // practices-allow types: a shell script, as ssh passes it on
        script: &str,
        // practices-allow types: bytes, as the script reads them
        input: Option<&[u8]>,
    ) -> Result<String, String> {
        let cant =
            |e: std::io::Error| format!("Crake couldn\u{2019}t run ssh to {}: {e}", self.host);
        let mut ssh = self
            .command()
            .arg(script)
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(cant)?;
        if let (Some(bytes), Some(mut stdin)) = (input, ssh.stdin.take()) {
            // A refusal shows in ssh's own words below.
            let _ = stdin.write_all(bytes);
        }
        let done = ssh.wait_with_output().map_err(cant)?;
        if done.status.success() {
            return Ok(String::from_utf8_lossy(&done.stdout).into_owned());
        }
        let said = String::from_utf8_lossy(&done.stderr);
        Err(format!(
            "Crake couldn\u{2019}t reach {} over ssh. It said: \u{201c}{}\u{201d}",
            self.host,
            said.trim().lines().last().unwrap_or_default()
        ))
    }
}

/// The helper's path there, for this version of Crake.
fn remote_path() -> String {
    format!("{FOLDER}/crake-link-{}", env!("CARGO_PKG_VERSION"))
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    /// An ssh that runs what it's given in `home`, as a machine would.
    fn fake_ssh(dir: &Path, home: &Path) -> PathBuf {
        let ssh = dir.join("ssh");
        std::fs::write(
            &ssh,
            format!(
                "#!/bin/sh\n\
                 while [ \"$1\" = -T ] || [ \"$1\" = -o ]; do\n\
                 \x20 [ \"$1\" = -o ] && shift\n\
                 \x20 shift\n\
                 done\n\
                 [ \"$1\" = vm ] || {{ echo \"ssh: Could not resolve hostname $1\" >&2; exit 255; }}\n\
                 shift\n\
                 cd {} && exec sh -c \"$*\"\n",
                home.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&ssh, std::fs::Permissions::from_mode(0o755)).unwrap();
        ssh
    }

    #[test]
    fn the_helper_is_copied_once_for_the_machine_s_kind() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        std::fs::create_dir(&home).unwrap();
        let helper = dir.path().join("crake-link");
        std::fs::write(&helper, b"#!/bin/sh\necho helper\n").unwrap();
        let ssh = fake_ssh(dir.path(), &home);
        let vm = Remote {
            program: &ssh,
            host: "vm",
        };
        let mut asked = None;
        let path = vm
            .ensure(|arch| {
                asked = Some(arch.to_owned());
                Some(helper.clone())
            })
            .unwrap();
        assert_eq!(asked.as_deref(), Some(std::env::consts::ARCH));
        let copied = home.join(&path);
        assert_eq!(std::fs::read(&copied).unwrap(), b"#!/bin/sh\necho helper\n");
        assert!(std::fs::metadata(&copied).unwrap().permissions().mode() & 0o111 != 0);
        // Once there, it isn't looked for again.
        assert_eq!(vm.ensure(|_| panic!("copied again")).unwrap(), path);
    }

    #[test]
    fn a_machine_ssh_can_t_reach_is_said_in_ssh_s_words() {
        let dir = tempfile::tempdir().unwrap();
        let ssh = fake_ssh(dir.path(), dir.path());
        let elsewhere = Remote {
            program: &ssh,
            host: "elsewhere",
        };
        let said = elsewhere.ensure(|_| None).unwrap_err();
        assert!(
            said.contains("reach elsewhere over ssh")
                && said.contains("Could not resolve hostname elsewhere"),
            "{said}"
        );
    }

    #[test]
    fn the_helper_keeps_to_a_device_or_the_default_route() {
        let tun = Device("tun0".into());
        assert_eq!(
            Remote::helper_args("p", Some(&tun)),
            ["p", "--device", "tun0"]
        );
        assert_eq!(Remote::helper_args("p", None), ["p", "--source", "auto"]);
        let ssh = Path::new("ssh");
        let vm = Remote {
            program: ssh,
            host: "acme-vm",
        };
        let options = vm.options();
        assert_eq!(options.last().map(String::as_str), Some("acme-vm"));
        assert!(options.join(" ").contains("-o BatchMode=yes"));
    }
}
