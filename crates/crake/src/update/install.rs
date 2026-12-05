//! "Install now": the downloaded installer opened, and waited for. When it
//! closes and this Crake still runs, nothing was installed (the password
//! wasn't given, Windows was answered No): the notice says "ready to
//! install" again. Installed, the installer itself starts the new Crake
//! (the Mac's postinstall; Windows' finish page, its "Open Crake" ticked).

use std::path::Path;
#[cfg(any(windows, target_os = "macos"))]
use std::process::Command;

/// What Windows' installer is told: an upgrade Crake started, so its
/// finish page ticks "Open Crake" (packaging/windows/crake.nsi).
#[cfg(windows)]
const OPEN_CRAKE: &str = "/OPENCRAKE";

/// Opens the installer and returns once it has closed.
pub fn open(file: &Path) -> std::io::Result<()> {
    run(file)
}

/// macOS: Installer, which checks the package's signature; marked as
/// downloaded first, so Gatekeeper checks its notarization too (a file
/// curl wrote carries no such mark).
#[cfg(target_os = "macos")]
fn run(file: &Path) -> std::io::Result<()> {
    Command::new("xattr")
        .args(["-w", "com.apple.quarantine", &quarantine()])
        .arg(file)
        .status()?;
    Command::new("open").arg("-W").arg(file).status()?;
    Ok(())
}

/// The quarantine mark's text: flags, the time in hex, who downloaded it.
#[cfg(target_os = "macos")]
fn quarantine() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    format!("0081;{now:x};Crake;")
}

/// Windows: started as the system starts a program a person opened, so it
/// can ask whether to let it make changes.
#[cfg(windows)]
fn run(file: &Path) -> std::io::Result<()> {
    let file = file.to_string_lossy().replace('\'', "''");
    let mut cmd = Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        &format!("Start-Process -FilePath '{file}' -ArgumentList '{OPEN_CRAKE}' -Wait"),
    ]);
    crate::sys::no_console(&mut cmd);
    cmd.status()?;
    Ok(())
}

/// Elsewhere a version's page has its package; nothing is downloaded.
#[cfg(not(any(windows, target_os = "macos")))]
fn run(_file: &Path) -> std::io::Result<()> {
    Err(std::io::Error::other(
        "Crake installs a new version on Windows and macOS only.",
    ))
}
