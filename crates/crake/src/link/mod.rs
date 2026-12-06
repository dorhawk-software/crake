//! A tunnel through another machine, the app's side
//! (docs/engineering/another-machine.md). craked can't run docker (its
//! service keeps it from Docker's socket), so the app starts the helper,
//! as the person, and hands craked the helper's stdin and stdout
//! (`OpenLink`: on Unix one end of a socketpair as a descriptor, on Windows
//! the pipes' handles, which craked takes over); craked reads and writes
//! them itself.

#[cfg(unix)]
pub mod answer;
#[cfg(unix)]
pub mod asked;
pub mod containers;
mod ends;
pub mod image;
mod place;
#[cfg(unix)]
pub mod relay;
pub mod restarts;
pub mod ssh;
pub mod ssh_hosts;
pub mod ssh_look;
#[cfg(unix)]
pub mod stand_in;
pub mod start;
mod tar;
pub use ends::LinkEnds;
pub use place::{ContainerName, Host, Place, docker_args, image};
pub use start::{off, on};

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// docker, as the person runs it: found where it was installed, and on
/// Windows without a console window of its own popping up.
pub(crate) fn docker() -> std::process::Command {
    let path = std::env::var_os("PATH");
    let program = docker_program(path.as_deref(), &docker_dirs());
    let mut docker = std::process::Command::new(&program);
    // Its folder on its PATH: docker runs its plugins and credential
    // helpers (Docker Desktop's docker-credential-desktop) from there.
    if let Some(dir) = program.parent().filter(|d| !d.as_os_str().is_empty()) {
        let dirs =
            std::iter::once(dir.to_owned()).chain(path.iter().flat_map(std::env::split_paths));
        if let Ok(joined) = std::env::join_paths(dirs) {
            docker.env("PATH", joined);
        }
    }
    crate::sys::no_console(&mut docker);
    docker
}

/// Where docker may be besides PATH. macOS: an app started from the
/// Finder has only the system's folders on PATH, and docker is Docker
/// Desktop's (/usr/local/bin, or ~/.docker/bin without its links) or
/// Homebrew's (Colima's).
fn docker_dirs() -> Vec<PathBuf> {
    if !cfg!(target_os = "macos") {
        return Vec::new();
    }
    let mut dirs: Vec<PathBuf> = vec!["/opt/homebrew/bin".into(), "/usr/local/bin".into()];
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(Path::new(&home).join(".docker").join("bin"));
    }
    dirs.push("/Applications/Docker.app/Contents/Resources/bin".into());
    dirs
}

/// docker on PATH, else the first of `extra` that has it, else the bare
/// name (whose failure says docker isn't there).
fn docker_program(path: Option<&OsStr>, extra: &[PathBuf]) -> PathBuf {
    let on_path = path.is_some_and(|p| {
        std::env::split_paths(p).any(|dir| crate::sys::executable(&dir.join("docker")))
    });
    if on_path {
        return PathBuf::from("docker");
    }
    extra
        .iter()
        .map(|dir| dir.join("docker"))
        .find(|p| crate::sys::executable(p))
        .unwrap_or_else(|| PathBuf::from("docker"))
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    fn installed(dir: &Path) {
        let docker = dir.join("docker");
        std::fs::write(&docker, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&docker, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn docker_is_found_where_it_was_installed() {
        let on_path = tempfile::tempdir().unwrap();
        let brew = tempfile::tempdir().unwrap();
        let empty = tempfile::tempdir().unwrap();
        installed(on_path.path());
        installed(brew.path());
        let extra = [empty.path().to_owned(), brew.path().to_owned()];
        // On PATH: as the person's terminal would run it.
        let path = std::env::join_paths([empty.path(), on_path.path()]).unwrap();
        assert_eq!(docker_program(Some(&path), &extra), Path::new("docker"));
        // Not on PATH (an app started from the Finder): where it is.
        let path = std::env::join_paths([empty.path()]).unwrap();
        assert_eq!(
            docker_program(Some(&path), &extra),
            brew.path().join("docker")
        );
        // Nowhere: the bare name, whose failure says so.
        assert_eq!(docker_program(None, &[]), Path::new("docker"));
    }
}
