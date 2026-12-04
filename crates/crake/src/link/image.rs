//! The helper's image, made here the first time it's needed: the static
//! helper Crake ships, alone in an image (`docker import`), named for this
//! version of Crake. Nothing is pulled from a registry.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command as Process, Stdio};

use super::image;
use super::tar::Tar;

/// Where packages put the helper, a static Linux binary: Debian's,
/// Ubuntu's and Fedora's; Arch's (which keeps helpers in /usr/lib).
const PACKAGED: [&str; 2] = ["/usr/libexec/crake/crake-link", "/usr/lib/crake/crake-link"];
/// The helper's path inside the image.
const INSIDE: &str = "crake-link";

/// The image is there, imported now if it wasn't.
pub fn ensure() -> Result<(), String> {
    ensure_from(helper())
}

/// The image is there, imported from `helper` (the static binary) if it
/// wasn't.
pub fn ensure_from(helper: Option<PathBuf>) -> Result<(), String> {
    let inspected = Process::new("docker")
        .args(["image", "inspect", "--format", "{{.Id}}", &image()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("Crake couldn\u{2019}t run docker: {e}"))?;
    if inspected.success() {
        return Ok(());
    }
    let helper = helper.ok_or_else(|| {
        "Crake\u{2019}s helper for other machines isn\u{2019}t installed here: it comes with \
         Crake\u{2019}s package for Debian, Ubuntu, Fedora and Arch."
            .to_owned()
    })?;
    let bytes = std::fs::read(&helper)
        .map_err(|e| format!("Crake couldn\u{2019}t read {}: {e}", helper.display()))?;
    import(&Tar::one_file(INSIDE, &bytes))
}

/// The helper: the package's, or a development build's static one
/// (`cargo build -p crake-link --target <arch>-unknown-linux-musl`, beside
/// the app's own target folder).
fn helper() -> Option<PathBuf> {
    if let Some(packaged) = PACKAGED.iter().map(PathBuf::from).find(|p| p.is_file()) {
        return Some(packaged);
    }
    let exe = std::env::current_exe().ok()?;
    let profile = exe.parent()?;
    let target = profile.parent()?;
    let musl = format!("{}-unknown-linux-musl", std::env::consts::ARCH);
    Some(target.join(musl).join(profile.file_name()?).join(INSIDE)).filter(|p| p.is_file())
}

/// `docker import` of `tar`, the helper its entry point.
fn import(tar: &Tar) -> Result<(), String> {
    let cant =
        |e: std::io::Error| format!("Crake couldn\u{2019}t make its helper\u{2019}s image: {e}");
    let mut docker = Process::new("docker")
        .args([
            "import",
            "--change",
            &format!("ENTRYPOINT [\"/{INSIDE}\"]"),
            "-",
            &image(),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(cant)?;
    docker
        .stdin
        .take()
        .expect("asked for a pipe")
        .write_all(&tar.0)
        .map_err(cant)?;
    let done = docker.wait_with_output().map_err(cant)?;
    if done.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&done.stderr);
    Err(format!(
        "Crake couldn\u{2019}t make its helper\u{2019}s image. Docker said: \u{201c}{}\u{201d}",
        said.trim()
    ))
}
