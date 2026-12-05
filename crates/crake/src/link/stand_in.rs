//! Crake's stand-in for a container client's browser (K's "tab",
//! docs/engineering/another-machine.md): the helper, named `xdg-open`,
//! copied into the client's container for its sign-in command and put
//! first in that command's PATH (and its BROWSER), so a page the client
//! opens comes to Crake's relay (`crake_proto::link::page`).

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use crake_proto::link::page::STAND_IN;

use super::place::ContainerName;

/// The helper's own name beside the stand-in: what lists the client's
/// listeners and carries the page's answer to one (`answer`).
// practices-allow types: a file's name in the container
pub const HELPER: &str = "crake-link";
/// Where it goes in the container.
// practices-allow types: a folder in the container
pub const DIR: &str = "/tmp/crake-sign-in";
/// The PATH of a container whose image names none: Docker's own.
// practices-allow types: Docker's default PATH, as Docker writes it
const DOCKER_S_PATH: &str = "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";

/// The stand-in in place: the sign-in command's PATH, its folder first.
#[derive(Debug, PartialEq, Eq)]
pub struct Placed {
    path: String,
}

impl Placed {
    /// `docker exec`'s settings for the sign-in command.
    pub fn settings(&self, exec: &mut Command) {
        exec.arg("-e")
            .arg(format!("PATH={}", self.path))
            .arg("-e")
            .arg(format!("BROWSER={DIR}/{STAND_IN}"));
    }
}

/// The helper put in `container` as its browser, with `docker` (a new
/// command each time it's asked for).
pub fn place(
    docker: impl Fn() -> Command,
    container: &ContainerName,
    helper: &Path,
) -> Result<Placed, String> {
    static PLACED: AtomicUsize = AtomicUsize::new(0);
    let nth = PLACED.fetch_add(1, Ordering::Relaxed);
    let here = std::env::temp_dir().join(format!("crake-sign-in-{}-{nth}", std::process::id()));
    let copied = copy_as_browser(helper, &here).and_then(|()| {
        succeeded(
            docker()
                .arg("cp")
                .arg(here.join("."))
                .arg(format!("{}:{DIR}", container.0)),
        )
    });
    let _ = std::fs::remove_dir_all(&here);
    copied?;
    let path = image_path(docker(), container).unwrap_or_else(|| DOCKER_S_PATH.to_owned());
    Ok(Placed {
        path: format!("{DIR}:{path}"),
    })
}

/// The helper, as itself and as `xdg-open`, in a folder of its own here.
fn copy_as_browser(helper: &Path, here: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let couldnt = |e: std::io::Error| format!("Crake couldn\u{2019}t copy its helper: {e}.");
    std::fs::create_dir_all(here).map_err(couldnt)?;
    let own = here.join(HELPER);
    std::fs::copy(helper, &own).map_err(couldnt)?;
    // literal: rwxr-xr-x, a program anyone in the container may run
    std::fs::set_permissions(&own, std::fs::Permissions::from_mode(0o755)).map_err(couldnt)?;
    std::fs::hard_link(&own, here.join(STAND_IN)).map_err(couldnt)
}

/// A docker command that has to work.
fn succeeded(command: &mut Command) -> Result<(), String> {
    let output = command
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Crake couldn\u{2019}t run docker: {e}."))?;
    if output.status.success() {
        return Ok(());
    }
    Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
}

/// The PATH the container's image sets, if it sets one.
fn image_path(mut docker: Command, container: &ContainerName) -> Option<String> {
    let output = docker
        .args([
            "inspect",
            "--format",
            "{{range .Config.Env}}{{println .}}{{end}}",
        ])
        .arg(&container.0)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    path_in(&String::from_utf8_lossy(&output.stdout)).map(str::to_owned)
}

/// PATH's value among an image's settings, one per line.
// practices-allow types: docker inspect's own lines, read here only
fn path_in(settings: &str) -> Option<&str> {
    settings
        .lines()
        .find_map(|line| line.strip_prefix("PATH="))
        .filter(|path| !path.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn the_image_s_path_comes_after_the_stand_in() {
        assert_eq!(
            path_in("HOSTNAME=x\nPATH=/opt/nbvpn/bin:/usr/bin\nLANG=C\n"),
            Some("/opt/nbvpn/bin:/usr/bin")
        );
        assert_eq!(path_in("LANG=C\n"), None);
        assert_eq!(path_in("PATH=\n"), None);
    }

    /// A fake docker that copies what `cp` was given to `container`, and
    /// says the image's settings.
    fn fake_docker(container: &Path) -> String {
        format!(
            "#!/bin/sh\ncase \"$1\" in\n  cp) cp -R \"$2\" '{}' ;;\n  inspect) printf \
             'PATH=/opt/nbvpn/bin:/usr/bin\\n' ;;\n  *) exit 1 ;;\nesac\n",
            container.display()
        )
    }

    #[test]
    fn the_helper_goes_in_as_xdg_open_first_in_the_path() {
        let dir = tempfile::tempdir().unwrap();
        let container = dir.path().join("container");
        let docker = dir.path().join("docker");
        std::fs::write(&docker, fake_docker(&container)).unwrap();
        std::fs::set_permissions(&docker, std::fs::Permissions::from_mode(0o755)).unwrap();
        let helper = dir.path().join("crake-link");
        std::fs::write(&helper, "the helper").unwrap();
        let placed = place(
            || Command::new(&docker),
            &ContainerName("nordbank-vpn".into()),
            &helper,
        )
        .unwrap();
        let mut exec = Command::new("docker");
        placed.settings(&mut exec);
        assert_eq!(
            exec.get_args().collect::<Vec<_>>(),
            [
                "-e",
                "PATH=/tmp/crake-sign-in:/opt/nbvpn/bin:/usr/bin",
                "-e",
                "BROWSER=/tmp/crake-sign-in/xdg-open",
            ]
        );
        for name in [STAND_IN, HELPER] {
            let placed = container.join(name);
            assert_eq!(std::fs::read_to_string(&placed).unwrap(), "the helper");
            let mode = std::fs::metadata(&placed).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o755, "{name}");
        }
    }

    #[test]
    fn docker_s_refusal_is_said() {
        let dir = tempfile::tempdir().unwrap();
        let helper = dir.path().join("crake-link");
        std::fs::write(&helper, "the helper").unwrap();
        let refused = place(
            || {
                let mut c = Command::new("sh");
                c.args([
                    "-c",
                    "echo 'No such container: nordbank-vpn' >&2; exit 1",
                    "docker",
                ]);
                c
            },
            &ContainerName("nordbank-vpn".into()),
            &helper,
        );
        assert_eq!(refused, Err("No such container: nordbank-vpn".into()));
    }
}
