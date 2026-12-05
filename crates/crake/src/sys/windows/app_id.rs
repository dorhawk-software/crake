//! Crake's notifications as Crake's: an AppUserModelID registered for
//! this user (`HKCU\Software\Classes\AppUserModelId\software.dorhawk.Crake`:
//! "Crake" and the bird's icon, where Windows looks for an unpackaged
//! app's name), which every notification names. Until 0.21.0 they named
//! none, and notify-rust credited them to "Windows PowerShell". If the
//! registry can't be written they stay PowerShell's: an ID with no name
//! would show as itself. (Windows keeps a notification under an ID nobody
//! registered too: seen on CI's runner, 2026-12-05.)

use std::path::Path;
use std::sync::LazyLock;

use crake_os::windows::registry::{self, Root, Value};

/// An AppUserModelID: the name Windows files a notification under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppId(pub &'static str);

pub const APP_ID: AppId = AppId("software.dorhawk.Crake");
const KEY: &str = r"Software\Classes\AppUserModelId\software.dorhawk.Crake";
/// The installer puts the bird's icon beside crake.exe (crake.nsi).
const ICON: &str = "crake.ico";

/// The ID to name, registered on first use; None if it couldn't be.
pub fn here() -> Option<AppId> {
    static HERE: LazyLock<bool> = LazyLock::new(|| {
        let registered = std::env::current_exe().and_then(|exe| register(&exe));
        if let Err(e) = &registered {
            eprintln!("crake: notifications stay PowerShell's: {e}");
        }
        registered.is_ok()
    });
    (*HERE).then_some(APP_ID)
}

/// Its name, and the icon beside `exe` if there is one (a development
/// build has none: Windows then shows a blank square).
fn register(exe: &Path) -> std::io::Result<()> {
    registry::set_value(Root::CurrentUser, KEY, "DisplayName", &Value::Sz("Crake"))?;
    let icon = exe.with_file_name(ICON);
    if icon.exists() {
        let icon = icon.display().to_string();
        registry::set_value(Root::CurrentUser, KEY, "IconUri", &Value::Sz(&icon))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use notify_rust::Notification;

    /// The value `name` of Crake's key, as PowerShell reads it.
    fn registered(name: &str) -> String {
        ps(&format!(
            "(Get-ItemProperty 'HKCU:\\{}').{name}",
            super::KEY
        ))
    }

    // practices-allow types: a PowerShell command, as it is typed
    fn ps(script: &str) -> String {
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    /// How many of Crake's notifications Windows keeps in its history.
    fn kept() -> usize {
        ps(&format!(
            "[void][Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, \
             ContentType = WindowsRuntime]; \
             ([Windows.UI.Notifications.ToastNotificationManager]::History.GetHistory('{}')).Count",
            super::APP_ID.0
        ))
        .parse()
        .expect("PowerShell counted them")
    }

    /// Writes this user's registry and shows a notification: only on CI's
    /// Windows runner (CRAKE_WINDOWS_ADMIN), never a person's Windows.
    #[test]
    fn crakes_name_and_icon_are_registered_and_its_notifications_kept() {
        if std::env::var("CRAKE_WINDOWS_ADMIN").is_err() {
            eprintln!(
                "skipped: it writes the registry; CI's Windows runner sets CRAKE_WINDOWS_ADMIN"
            );
            return;
        }
        let dir = std::env::temp_dir().join(format!("crake-app-id-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let icon = dir.join(super::ICON);
        std::fs::write(&icon, b"an icon").unwrap();
        super::register(&dir.join("crake.exe")).unwrap();
        assert_eq!(registered("DisplayName"), "Crake");
        assert_eq!(registered("IconUri"), icon.display().to_string());
        Notification::new()
            .summary("Crake's notification test")
            .body("From the tests of sys/windows/app_id.rs.")
            .app_id(super::APP_ID.0)
            .show()
            .unwrap();
        let end = Instant::now() + Duration::from_secs(10);
        while kept() == 0 && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(200));
        }
        let kept = kept();
        crake_os::windows::registry::delete_tree(
            crake_os::windows::registry::Root::CurrentUser,
            super::KEY,
        );
        std::fs::remove_dir_all(&dir).unwrap();
        assert_ne!(
            kept, 0,
            "Windows didn't take a notification under Crake's ID"
        );
    }
}
