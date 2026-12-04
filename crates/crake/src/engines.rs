//! Which VPN engines this computer has (CLAUDE.md: Packaging and
//! dependencies). Crake doesn't bundle them on Linux: openconnect speaks most
//! protocols, openvpn runs OpenVPN profiles (craked runs it), OpenVPN 3 runs
//! its own. A protocol whose engine is
//! missing says how to get it, instead of failing at connect.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// The openconnect that brought `--external-browser`.
const BROWSER_SINCE: u16 = 9;

/// openvpn3's configuration service, which Crake talks to over D-Bus.
const OPENVPN3_SERVICE: &str =
    "/usr/share/dbus-1/system-services/net.openvpn.v3.configuration.service";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Engines {
    pub openconnect: bool,
    /// The `openvpn` program, which craked runs for OpenVPN profiles.
    pub openvpn: bool,
    pub openvpn3: bool,
    /// strongSwan's charon and its vici plugin, which craked runs for
    /// IPsec tunnels (Linux only for now).
    pub strongswan: bool,
    /// openconnect can sign in through the browser (`--external-browser`,
    /// openconnect 9 and newer; Ubuntu 22.04 has 8.20).
    pub browser: bool,
    /// openconnect's version (major, minor), when it said.
    pub openconnect_version: Option<(u16, u16)>,
}

impl Engines {
    /// All there, as tests and demo mode assume.
    pub const ALL: Self = Self {
        openconnect: true,
        openvpn: true,
        openvpn3: true,
        strongswan: true,
        browser: true,
        openconnect_version: Some((9, 12)),
    };

    /// Look (blocking, quick: a few file checks and openconnect's --help).
    pub fn find() -> Self {
        let program = openconnect();
        let openconnect = runnable(Path::new(&program));
        let said = |arg: &str| {
            let mut cmd = std::process::Command::new(&program);
            crate::sys::no_console(&mut cmd);
            cmd.arg(arg)
                .env("LC_ALL", "C")
                .output()
                .map(|o| {
                    String::from_utf8_lossy(&o.stdout).into_owned()
                        + &String::from_utf8_lossy(&o.stderr)
                })
                .unwrap_or_default()
        };
        let (browser, openconnect_version) = if openconnect {
            (
                said("--help").contains("--external-browser"),
                version(&said("--version")),
            )
        } else {
            (false, None)
        };
        Self {
            openconnect,
            openvpn: openvpn_installed(),
            openvpn3: Path::new(OPENVPN3_SERVICE).exists(),
            strongswan: strongswan_installed(),
            browser,
            openconnect_version,
        }
    }

    /// Why signing in through the browser can't work here, if it can't.
    pub fn no_browser(&self) -> Option<String> {
        if !self.openconnect || self.browser {
            return None;
        }
        // An openconnect 9 without it is built so (Windows' has none, seen
        // on CI's Windows 2026-10-20): "needs 9; this computer has 9.12" said
        // nothing true.
        if let Some((major, minor)) = self.openconnect_version
            && major >= BROWSER_SINCE
        {
            return Some(format!(
                "Signing in through your browser isn\u{2019}t built into the openconnect \
                 Crake uses here ({major}.{minor}). Use a username and password or a certificate."
            ));
        }
        let has = self
            .openconnect_version
            .map(|(a, b)| format!("; this computer has {a}.{b}"))
            .unwrap_or_default();
        Some(format!(
            "Signing in through your browser needs openconnect 9 or newer{has}. \
             Use a username and password or a certificate."
        ))
    }

    /// What's missing for `protocol`, in a sentence with how to get it.
    pub fn missing(&self, protocol: &str) -> Option<&'static str> {
        match protocol {
            "" => None,
            "openvpn3" if !self.openvpn3 => Some(
                "Needs OpenVPN 3, which isn\u{2019}t installed. It comes from OpenVPN\u{2019}s own repository (openvpn.net, \u{201c}OpenVPN 3 Linux\u{201d}).",
            ),
            "openvpn3" => None,
            "openvpn" if !self.openvpn => Some(if cfg!(windows) {
                "Needs OpenVPN, which comes with Crake but is missing. Reinstall Crake."
            } else if cfg!(target_os = "macos") {
                "Needs openvpn, which isn\u{2019}t installed. Install it with Homebrew (brew.sh): brew install openvpn"
            } else {
                "Needs openvpn, which isn\u{2019}t installed: sudo apt install openvpn"
            }),
            "openvpn" => None,
            // Linux only for now (CLAUDE.md, 7k): on Windows and macOS the
            // card says "Not available".
            "ipsec" if !cfg!(target_os = "linux") => Some(IPSEC_LINUX_ONLY),
            // The command to install it is shown under this, with Copy.
            "ipsec" if !self.strongswan => Some("Needs strongSwan, which isn\u{2019}t installed:"),
            "ipsec" => None,
            // Docker's absence is said where the containers would be.
            // practices-allow types: craked's protocol words, as the rest of this match
            "link" => None,
            _ if !self.openconnect => Some(if cfg!(windows) {
                "Needs openconnect, which comes with Crake but is missing. Reinstall Crake."
            } else if cfg!(target_os = "macos") {
                "Needs openconnect, which isn\u{2019}t installed. Install it with Homebrew (brew.sh): brew install openconnect"
            } else {
                "Needs openconnect, which isn\u{2019}t installed: sudo apt install openconnect"
            }),
            _ => None,
        }
    }
}

/// IPsec where Crake doesn't run it yet.
pub const IPSEC_LINUX_ONLY: &str = "Crake runs IPsec on Linux only for now.";

/// Where each distribution puts strongSwan's charon (Debian and Ubuntu,
/// Fedora, Arch, and NixOS's system profile with `services.crake.ipsec`),
/// and its plugins.
const CHARONS: [(&str, &str); 5] = [
    ("/usr/lib/ipsec/charon", "/usr/lib/ipsec/plugins"),
    (
        "/usr/libexec/strongswan/charon",
        "/usr/lib64/strongswan/plugins",
    ),
    (
        "/usr/libexec/strongswan/charon",
        "/usr/lib/strongswan/plugins",
    ),
    ("/usr/lib/strongswan/charon", "/usr/lib/strongswan/plugins"),
    (
        "/run/current-system/sw/libexec/ipsec/charon",
        "/run/current-system/sw/lib/ipsec/plugins",
    ),
];

/// charon and its vici plugin (Debian has the plugin in another package,
/// strongswan-swanctl), where craked looks for them.
pub fn strongswan_installed() -> bool {
    cfg!(target_os = "linux")
        && CHARONS.iter().any(|(charon, plugins)| {
            crate::sys::executable(Path::new(charon))
                && Path::new(plugins).join("libstrongswan-vici.so").is_file()
        })
}

/// The command that installs what craked's charon needs here, from
/// /etc/os-release: Debian and Ubuntu split it into five packages, and
/// without --no-install-recommends bring a strongSwan service of their own.
pub fn strongswan_install(os_release: &str) -> String {
    let field = |key: &str| {
        os_release
            .lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.trim_matches('"').to_owned())
            .unwrap_or_default()
    };
    let (id, like) = (field("ID"), field("ID_LIKE"));
    let is = |name: &str| id == name || like.split_whitespace().any(|l| l == name);
    if is("nixos") {
        // A line for configuration.nix: the module brings strongSwan.
        "services.crake.ipsec = true;".into()
    } else if is("fedora") || is("rhel") {
        "sudo dnf install strongswan".into()
    } else if is("arch") {
        "sudo pacman -S strongswan".into()
    } else if is("suse") || id.starts_with("opensuse") {
        "sudo zypper install strongswan".into()
    } else {
        "sudo apt install --no-install-recommends strongswan-charon strongswan-swanctl \
         libstrongswan-standard-plugins libcharon-extauth-plugins libcharon-extra-plugins"
            .into()
    }
}

/// How to get openconnect back, in a sentence: Linux takes it from the
/// distribution, macOS from Homebrew, Windows has it from Crake's
/// installer.
pub const GET_OPENCONNECT: &str = if cfg!(windows) {
    "It comes with Crake, but it\u{2019}s missing: reinstall Crake."
} else if cfg!(target_os = "macos") {
    "Install it with Homebrew (brew.sh): brew install openconnect"
} else {
    "Install it with: sudo apt install openconnect"
};

/// openconnect's file name.
const PROGRAM: &str = if cfg!(windows) {
    "openconnect.exe"
} else {
    "openconnect"
};

/// The openconnect to run: CRAKE_OPENCONNECT (development), openconnect on
/// PATH, or one where Crake knows to look (`extra_dirs`).
pub fn openconnect() -> OsString {
    let path = std::env::var_os("PATH");
    find_openconnect(
        std::env::var_os("CRAKE_OPENCONNECT"),
        path.as_deref(),
        &extra_dirs(),
    )
}

/// Where openconnect may be besides PATH. Linux: the administrators'
/// folders (Debian installs it in /usr/sbin, which its users' PATH leaves
/// out). Windows: the copy Crake ships in its own folder. macOS:
/// Homebrew's (an app started from the Finder has no Homebrew on PATH).
fn extra_dirs() -> Vec<PathBuf> {
    if cfg!(windows) {
        std::env::current_exe()
            .ok()
            .and_then(|exe| Some(vec![exe.parent()?.join("openconnect")]))
            .unwrap_or_default()
    } else if cfg!(target_os = "macos") {
        vec!["/opt/homebrew/bin".into(), "/usr/local/bin".into()]
    } else {
        vec!["/usr/sbin".into(), "/sbin".into()]
    }
}

fn find_openconnect(given: Option<OsString>, path: Option<&OsStr>, extra: &[PathBuf]) -> OsString {
    if let Some(program) = given {
        return program;
    }
    let on_path = path.is_some_and(|p| {
        std::env::split_paths(p).any(|dir| crate::sys::executable(&dir.join("openconnect")))
    });
    if !on_path
        && let Some(found) = extra
            .iter()
            .map(|dir| dir.join(PROGRAM))
            .find(|p| crate::sys::executable(p))
    {
        return found.into_os_string();
    }
    "openconnect".into()
}

/// openvpn is installed where craked looks for it: on PATH, in the
/// administrators' folders (Debian's /usr/sbin), Homebrew's on macOS, or
/// beside Crake on Windows (its installer brings it).
pub fn openvpn_installed() -> bool {
    if cfg!(windows) {
        return std::env::current_exe().ok().is_some_and(|exe| {
            exe.with_file_name("openvpn")
                .join("bin")
                .join("openvpn.exe")
                .is_file()
        });
    }
    let extra: Vec<PathBuf> = if cfg!(target_os = "macos") {
        vec!["/opt/homebrew/sbin".into(), "/usr/local/sbin".into()]
    } else {
        vec!["/usr/sbin".into(), "/sbin".into()]
    };
    runnable(Path::new("openvpn"))
        || extra
            .iter()
            .any(|dir| crate::sys::executable(&dir.join("openvpn")))
}

/// openconnect's version from `openconnect --version` ("OpenConnect version
/// v8.20-1").
fn version(said: &str) -> Option<(u16, u16)> {
    let v = said
        .split_whitespace()
        .filter_map(|w| w.strip_prefix('v'))
        .find(|v| v.starts_with(|c: char| c.is_ascii_digit()))?;
    let mut parts = v.split(|c: char| !c.is_ascii_digit());
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

/// `program` can be run: a path that exists, or a name found on PATH.
fn runnable(program: &Path) -> bool {
    let executable = crate::sys::executable;
    if program.components().count() > 1 {
        return executable(program);
    }
    std::env::var_os("PATH").is_some_and(|paths| {
        std::env::split_paths(&paths).any(|dir| executable(&dir.join(program)))
    })
}

/// openconnect told of the certificates the user trusts that it doesn't
/// read itself (the Keychain's on a Mac: `sys::trusted_cafile`), so a
/// company's own root counts as it does on Linux.
pub fn trust_users_roots(cmd: &mut std::process::Command) {
    if let Some(file) = crate::sys::trusted_cafile() {
        cmd.arg(format!("--cafile={}", file.display()));
    }
}

/// Start a program. "Text file busy" (another thread had just forked while
/// the file was being written, as tests write fake engines) passes in a
/// moment: tried again a few times.
pub fn spawn(cmd: &mut std::process::Command) -> std::io::Result<std::process::Child> {
    const TRIES: u32 = 10;
    const PAUSE: std::time::Duration = std::time::Duration::from_millis(20);
    let mut tried = 1;
    loop {
        match cmd.spawn() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy && tried < TRIES => {
                tried += 1;
                std::thread::sleep(PAUSE);
            }
            done => return done,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strongswans_install_is_said_for_each_distribution() {
        let said = |release: &str| strongswan_install(release);
        assert!(
            said("ID=ubuntu\nID_LIKE=debian\n")
                .starts_with("sudo apt install --no-install-recommends")
        );
        assert_eq!(said("ID=fedora\n"), "sudo dnf install strongswan");
        assert_eq!(
            said("ID=\"rocky\"\nID_LIKE=\"rhel centos fedora\"\n"),
            "sudo dnf install strongswan"
        );
        assert_eq!(said("ID=arch\n"), "sudo pacman -S strongswan");
        assert_eq!(
            said("ID=opensuse-tumbleweed\n"),
            "sudo zypper install strongswan"
        );
        // NixOS installs nothing by hand: the module's option brings it.
        assert_eq!(said("ID=nixos\n"), "services.crake.ipsec = true;");
    }

    #[test]
    fn says_what_a_protocol_is_missing() {
        let none = Engines {
            openconnect: false,
            openvpn: false,
            openvpn3: false,
            strongswan: false,
            browser: false,
            openconnect_version: None,
        };
        // Linux: from the distribution; macOS: Homebrew; Windows: it came
        // with Crake.
        let how = if cfg!(windows) {
            "Reinstall Crake"
        } else if cfg!(target_os = "macos") {
            "brew install openconnect"
        } else {
            "sudo apt install openconnect"
        };
        assert!(none.missing("gp").unwrap().contains(how));
        assert!(none.missing("openvpn3").unwrap().contains("OpenVPN 3"));
        let openvpn = if cfg!(windows) {
            "Reinstall Crake"
        } else if cfg!(target_os = "macos") {
            "brew install openvpn"
        } else {
            "sudo apt install openvpn"
        };
        assert!(none.missing("openvpn").unwrap().contains(openvpn));
        let both = Engines::ALL;
        assert_eq!(both.missing("anyconnect"), None);
        assert_eq!(both.missing("openvpn3"), None);
        let oc = Engines {
            openvpn3: false,
            strongswan: false,
            ..Engines::ALL
        };
        assert_eq!(oc.missing("auto"), None);
        assert!(oc.missing("openvpn3").is_some());
    }

    #[test]
    fn finds_programs_on_the_path() {
        // The system's shell, by name and by path.
        #[cfg(unix)]
        let (name, path) = ("sh", "/bin/sh");
        #[cfg(windows)]
        let (name, path) = ("cmd", r"C:\Windows\System32\cmd.exe");
        assert!(runnable(Path::new(name)));
        assert!(runnable(Path::new(path)));
        assert!(!runnable(Path::new("surely-not-a-program-here")));
    }

    #[cfg(unix)]
    #[test]
    fn finds_openconnect_where_debian_puts_it() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let (bin, sbin) = (root.path().join("bin"), root.path().join("sbin"));
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::create_dir_all(&sbin).unwrap();
        let program = sbin.join("openconnect");
        std::fs::write(&program, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let admin = [sbin.clone()];
        // A user's PATH without sbin (Debian): found there, by its path.
        assert_eq!(
            find_openconnect(None, Some(bin.as_os_str()), &admin),
            program.as_os_str()
        );
        // On PATH (Ubuntu's users have sbin): by name, as PATH finds it.
        let path = std::env::join_paths([&bin, &sbin]).unwrap();
        assert_eq!(find_openconnect(None, Some(&path), &admin), "openconnect");
        // Nowhere: by name, so the error names it.
        assert_eq!(
            find_openconnect(None, Some(bin.as_os_str()), &[]),
            "openconnect"
        );
        // CRAKE_OPENCONNECT wins.
        assert_eq!(
            find_openconnect(Some("/opt/oc".into()), Some(&path), &admin),
            "/opt/oc"
        );
    }

    #[test]
    fn browser_sign_in_needs_openconnect_9() {
        assert_eq!(
            version("OpenConnect version v8.20-1\nUsing GnuTLS"),
            Some((8, 20))
        );
        assert_eq!(version("OpenConnect verze v9.12-3.3"), Some((9, 12)));
        assert_eq!(version("nothing"), None);
        let jammy = Engines {
            browser: false,
            openconnect_version: Some((8, 20)),
            ..Engines::ALL
        };
        assert_eq!(
            jammy.no_browser().unwrap(),
            "Signing in through your browser needs openconnect 9 or newer; \
             this computer has 8.20. Use a username and password or a certificate."
        );
        assert_eq!(Engines::ALL.no_browser(), None);
        let windows = Engines {
            browser: false,
            openconnect_version: Some((9, 12)),
            ..Engines::ALL
        };
        assert_eq!(
            windows.no_browser().unwrap(),
            "Signing in through your browser isn\u{2019}t built into the openconnect Crake \
             uses here (9.12). Use a username and password or a certificate."
        );
    }
}
