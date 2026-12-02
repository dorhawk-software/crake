//! Each tunnel's adapter on Windows, `crake-<name>`: made for its run with
//! OpenVPN's tapctl (beside openvpn.exe) and removed after it. OpenVPN's:
//! ovpn-dco (data channel offload, openvpn 2.7's default), or tap-windows6
//! for a gateway that can't take offload. openconnect's: tap-windows6,
//! which openconnect opens by its name (`--interface`) before it would
//! make a Wintun adapter; until 2026-12-02 it made Wintun's, and Crake's
//! installer carried wintun.dll, whose licence SignPath Foundation can't
//! sign an installer with (platforms.md, Signing). Both drivers come with
//! Crake's installer.

use std::path::Path;

use anyhow::{Result, bail};
use tokio::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// tapctl, beside the openvpn Crake runs.
fn tapctl(openvpn: &Path) -> std::path::PathBuf {
    openvpn.with_file_name("tapctl.exe")
}

/// Which driver an adapter is made with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Driver {
    /// ovpn-dco: OpenVPN with data channel offload.
    Dco,
    /// tap-windows6: OpenVPN without offload, and openconnect.
    Tap,
}

impl Driver {
    /// tapctl's hardware ID for it.
    fn hwid(self) -> &'static str {
        match self {
            Self::Dco => "ovpn-dco",
            Self::Tap => r"root\tap0901",
        }
    }
}

/// Make `name` (any of that name first goes: a run that didn't end well,
/// or the other driver's).
pub async fn make(openvpn: &Path, name: &str, driver: Driver) -> Result<()> {
    remove(openvpn, name).await;
    let hwid = driver.hwid();
    let out = Command::new(tapctl(openvpn))
        .args(["create", "--hwid", hwid, "--name", name])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .await?;
    if !out.status.success() {
        bail!(
            "making its adapter {name}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(())
}

/// Remove `name`, if it's there.
pub async fn remove(openvpn: &Path, name: &str) {
    let _ = Command::new(tapctl(openvpn))
        .args(["delete", name])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .await;
}
