//! The helper's image, made here the first time it's needed: the static
//! helper Crake ships, alone in an image (`docker import`), named for this
//! version of Crake. Nothing is pulled from a registry.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;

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
    let inspected = super::docker()
        .args(["image", "inspect", "--format", "{{.Id}}", &image()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("Crake couldn\u{2019}t run docker: {e}"))?;
    if inspected.success() {
        return Ok(());
    }
    let helper = helper.ok_or_else(|| not_installed(&docker_arch()))?;
    let bytes = std::fs::read(&helper)
        .map_err(|e| format!("Crake couldn\u{2019}t read {}: {e}", helper.display()))?;
    import(&Tar::one_file(INSIDE, &bytes))
}

/// The helper for Docker's machine: the package's, the one inside
/// Crake.app or beside crake.exe, or a development build's static one (`cargo build -p
/// crake-link --target <arch>-unknown-linux-musl`, beside the app's own
/// target folder).
fn helper() -> Option<PathBuf> {
    helper_with(super::docker())
}

/// The helper for the machine `docker` (a docker command, not yet run)
/// reaches.
pub fn helper_with(docker: std::process::Command) -> Option<PathBuf> {
    helper_for(&arch_of(docker))
}

/// The helper for a Linux machine of kind `arch`, wherever this Crake
/// keeps it.
// practices-allow types: an architecture's name, as Rust writes it
pub fn helper_for(arch: &str) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    places(&exe, arch).into_iter().find(|p| p.is_file())
}

/// Docker's machine's architecture as Rust names it ("aarch64",
/// "x86_64"); this computer's when Docker doesn't say.
fn docker_arch() -> String {
    arch_of(super::docker())
}

/// The architecture of the machine `docker` reaches, as Rust names it.
fn arch_of(mut docker: std::process::Command) -> String {
    let said = docker
        .args(["info", "--format", "{{.Architecture}}"])
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default();
    rust_arch(&said).to_owned()
}

/// An architecture as Rust names it: Docker says arm64 or amd64 on some
/// systems.
// practices-allow types: an architecture's name, as Docker and Rust write it
pub fn rust_arch(said: &str) -> &str {
    match said {
        "" => std::env::consts::ARCH,
        // practices-allow types: Docker's word for it, read as it comes
        "arm64" => "aarch64",
        // practices-allow types: Docker's word for it, read as it comes
        "amd64" => "x86_64",
        other => other,
    }
}

/// Where the helper for Docker's `arch` may be, for the app at `exe`.
// practices-allow types: an architecture's name, as Rust writes it
fn places(exe: &Path, arch: &str) -> Vec<PathBuf> {
    let mut at: Vec<PathBuf> = PACKAGED.iter().map(PathBuf::from).collect();
    let bin = exe
        .parent()
        .expect("the app's path names a file in a folder");
    // Windows' installer puts them beside crake.exe.
    at.push(bin.join(INSIDE).join(format!("linux-{arch}")));
    if let Some(contents) = bin.parent() {
        // Crake.app carries one for each of Docker's machines: Docker on a
        // Mac runs Linux in a machine of its own, arm64 on Apple Silicon.
        let carried = contents.join("Resources").join(INSIDE);
        at.push(carried.join(format!("linux-{arch}")));
    }
    if let (Some(target), Some(profile)) = (bin.parent(), bin.file_name()) {
        let musl = format!("{arch}-unknown-linux-musl");
        at.push(target.join(musl).join(profile).join(INSIDE));
    }
    at
}

/// Why there is no helper for Docker's `arch` to make the image from.
#[cfg(target_os = "macos")]
// practices-allow types: an architecture's name, as Rust writes it
pub fn not_installed(arch: &str) -> String {
    format!(
        "Crake\u{2019}s helper for other machines isn\u{2019}t inside Crake.app here \
         for Docker\u{2019}s {arch} machine."
    )
}

#[cfg(windows)]
// practices-allow types: an architecture's name, as Rust writes it
pub fn not_installed(arch: &str) -> String {
    format!(
        "Crake\u{2019}s helper for other machines isn\u{2019}t beside crake.exe here \
         for Docker\u{2019}s {arch} machine."
    )
}

#[cfg(target_os = "linux")]
// practices-allow types: an architecture's name, as Rust writes it
pub fn not_installed(arch: &str) -> String {
    format!(
        "Crake\u{2019}s helper for other machines isn\u{2019}t installed here: it comes \
         with Crake\u{2019}s package for Debian, Ubuntu, Fedora and Arch (Docker\u{2019}s \
         machine is {arch})."
    )
}

/// `docker import` of `tar`, the helper its entry point.
fn import(tar: &Tar) -> Result<(), String> {
    let cant =
        |e: std::io::Error| format!("Crake couldn\u{2019}t make its helper\u{2019}s image: {e}");
    let mut docker = super::docker()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_helper_is_looked_for_where_each_kind_of_crake_keeps_it() {
        let app = places(
            Path::new("/Applications/Crake.app/Contents/MacOS/crake"),
            "aarch64",
        );
        assert!(app.contains(&PathBuf::from(
            "/Applications/Crake.app/Contents/Resources/crake-link/linux-aarch64"
        )));
        let dev = places(Path::new("/src/crake/target/debug/crake"), "x86_64");
        assert!(dev.contains(&PathBuf::from(
            "/src/crake/target/x86_64-unknown-linux-musl/debug/crake-link"
        )));
        assert!(dev.contains(&PathBuf::from(PACKAGED[0])));
        let windows = places(Path::new("/Program Files/Crake/crake.exe"), "x86_64");
        assert!(windows.contains(&PathBuf::from(
            "/Program Files/Crake/crake-link/linux-x86_64"
        )));
    }

    #[test]
    fn docker_s_names_for_architectures_read_as_rust_s() {
        assert_eq!(rust_arch("arm64"), "aarch64");
        assert_eq!(rust_arch("amd64"), "x86_64");
        assert_eq!(rust_arch("aarch64"), "aarch64");
        assert_eq!(rust_arch(""), std::env::consts::ARCH);
    }
}
