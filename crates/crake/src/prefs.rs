//! What the app remembers for the user, apart from craked: how to introduce
//! itself to gateways that need it, and the notices the user has dismissed.
//! In `$XDG_STATE_HOME/crake/app.json` (`~/.local/state/crake/app.json`);
//! on Windows `%LOCALAPPDATA%\Crake\app.json` (`Dirs::file`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Prefs {
    /// Gateway → user agent, for gateways that only let Cisco's client in.
    #[serde(default)]
    pub user_agents: BTreeMap<GatewayAddress, String>,
    /// Gateway → the certificate the user trusted there ("Trust it"), for
    /// gateways no authority vouches for (`signin::trust`).
    #[serde(default)]
    pub trusted: BTreeMap<GatewayAddress, Trusted>,
    /// Tunnel → the hosts its container's client opened sign-in pages
    /// on, "Open the page" said once (`signin_view::page`).
    #[serde(default)]
    pub pages: BTreeMap<TunnelName, PageHosts>,
    /// Notices the user said "Got it" to, e.g. "anyconnect:acme".
    #[serde(default)]
    pub dismissed: BTreeSet<String>,
    /// "Copy for helpdesk" leaves host names and addresses out.
    #[serde(default)]
    pub hide_hosts: bool,
    /// "system", "light" or "dark".
    #[serde(default = "system")]
    pub appearance: String,
    /// When Crake routes a host.
    #[serde(default)]
    pub notify: Notify,
    /// Show the bird in the tray (the menu bar on macOS).
    #[serde(default = "yes")]
    pub show_bird: bool,
    /// Tunnels the user left on: switched on again when Crake starts at login.
    #[serde(default)]
    pub left_on: BTreeSet<String>,
    /// At login, switch on the tunnels left on (off: Crake only starts).
    #[serde(default)]
    pub reconnect: bool,
    /// macOS: Crake's service has run on this Mac (so "needs your OK" now
    /// means it was switched off: `service::wanted`).
    #[serde(default)]
    pub service_was_on: bool,
    /// Ask dorhawk.software once a day for the newest version (installs
    /// nothing else updates; on by default, decided by the user).
    #[serde(default = "yes")]
    pub check_versions: bool,
    /// When it was last asked (seconds since 1970).
    #[serde(default)]
    pub versions_checked_at: u64,
    /// What it said: the newest version then.
    #[serde(default)]
    pub newest_version: Option<String>,
    /// What notifications said of the newest version (`update::told`).
    #[serde(default)]
    pub told: Option<crate::update::Told>,
    /// The highest version whose What's new was seen (`whats_new`).
    #[serde(default)]
    pub seen_version: Option<String>,
    /// Not written (demo mode): nothing real is remembered.
    #[serde(skip)]
    pub scratch: bool,
    /// app.json was there when Crake started (none: a fresh install).
    #[serde(skip)]
    pub existed: bool,
}

/// A gateway's certificate the user trusted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trusted {
    /// "pin-sha256:…", as openconnect names it.
    pub pin: String,
    /// The day it was trusted ("2026-10-27").
    pub on: String,
}

/// A gateway's address, the same however it was written: New tunnel leaves
/// "https://" out since December 2026, and tunnels made before, or set up
/// by IT, may have it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(from = "String")]
pub struct GatewayAddress(String);

impl<T: AsRef<str>> From<T> for GatewayAddress {
    fn from(written: T) -> Self {
        let written = written.as_ref();
        let bare = written.strip_prefix("https://").unwrap_or(written);
        Self(bare.trim_end_matches('/').to_owned())
    }
}

/// A tunnel, by the name craked knows it by.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TunnelName(pub String);

/// A host a sign-in page was on, as its address wrote it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageHost(pub String);

// The page question is Unix only, as the relay is (signin_view::page).
#[cfg(unix)]
impl PageHost {
    pub fn of(page: &crake_proto::link::page::Page) -> Self {
        Self(page.host().to_owned())
    }
}

/// The hosts a tunnel's sign-in pages were opened on, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageHosts(pub Vec<PageHost>);

// The page question is Unix only, as the relay is (signin_view::page).
#[cfg(unix)]
impl PageHosts {
    pub fn has(&self, host: &PageHost) -> bool {
        self.0.contains(host)
    }

    /// The host opened last.
    pub fn last(&self) -> Option<&PageHost> {
        self.0.last()
    }

    pub fn add(&mut self, host: PageHost) {
        if !self.has(&host) {
            self.0.push(host);
        }
    }
}

impl gpui_kit::Global for Prefs {}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            user_agents: Default::default(),
            trusted: Default::default(),
            pages: Default::default(),
            dismissed: Default::default(),
            hide_hosts: false,
            appearance: system(),
            notify: Notify::default(),
            show_bird: true,
            left_on: Default::default(),
            reconnect: false,
            service_was_on: false,
            check_versions: true,
            versions_checked_at: 0,
            newest_version: None,
            told: None,
            seen_version: None,
            scratch: false,
            existed: false,
        }
    }
}

fn system() -> String {
    "system".into()
}
fn yes() -> bool {
    true
}

/// Where a system keeps a user's application state, as its environment
/// says.
#[derive(Clone, Debug, Default)]
struct Dirs {
    /// Windows: `%LOCALAPPDATA%`.
    local_app_data: Option<PathBuf>,
    /// `$XDG_STATE_HOME`.
    xdg_state: Option<PathBuf>,
    /// `$HOME`.
    home: Option<PathBuf>,
}

impl Dirs {
    fn from_env() -> Self {
        let var = |name| std::env::var_os(name).map(PathBuf::from);
        Self {
            local_app_data: var("LOCALAPPDATA"),
            xdg_state: var("XDG_STATE_HOME"),
            home: var("HOME"),
        }
    }

    /// The app's file: `%LOCALAPPDATA%\Crake\app.json` on Windows (which
    /// sets neither of the others; until 2026-12-06 Windows kept none),
    /// `$XDG_STATE_HOME/crake/app.json` or `~/.local/state/crake/app.json`
    /// elsewhere.
    fn file(&self, windows: bool) -> Option<PathBuf> {
        if windows {
            return Some(self.local_app_data.as_ref()?.join("Crake").join("app.json"));
        }
        let base = self
            .xdg_state
            .clone()
            .or_else(|| Some(self.home.as_ref()?.join(".local/state")))?;
        Some(base.join("crake/app.json"))
    }
}

fn path() -> Option<PathBuf> {
    Dirs::from_env().file(cfg!(windows))
}

/// "When Crake routes a host" in Settings: how it's told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "&'static str")]
pub enum Notify {
    /// "Say nothing".
    Nothing,
    #[default]
    Quiet,
    /// Omit names and addresses from routing and recovery alerts.
    Discreet,
    /// A notification and the call.
    Crex,
}

impl Notify {
    /// Its word in the preferences file and in Settings' list.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Nothing => "none",
            Self::Quiet => "quiet",
            Self::Discreet => "discreet",
            Self::Crex => "crex",
        }
    }
}

/// A word from another Crake is the default: one that can't be read would
/// lose every preference in the file (`Prefs::load`).
impl From<String> for Notify {
    fn from(word: String) -> Self {
        [Self::Nothing, Self::Quiet, Self::Crex, Self::Discreet]
            .into_iter()
            .find(|how| how.word() == word)
            .unwrap_or_default()
    }
}

impl From<Notify> for &'static str {
    fn from(how: Notify) -> Self {
        how.word()
    }
}

impl Prefs {
    pub fn load() -> Self {
        let read = path().and_then(|p| std::fs::read(p).ok());
        let existed = read.is_some();
        Self {
            existed,
            ..read
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default()
        }
    }

    pub fn save(&self) {
        if self.scratch {
            return;
        }
        let Some(p) = path() else { return };
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_vec_pretty(self) {
            // Whole or not at all.
            let tmp = p.with_extension("json.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(tmp, p);
            }
        }
    }

    /// The tunnel's "acts as AnyConnect" notice, while it should show.
    pub fn acting_as(&self, tunnel: &str, gateway: &str) -> Option<&str> {
        let ua = self.user_agents.get(&gateway.into())?;
        (!self.dismissed.contains(&format!("anyconnect:{tunnel}"))).then_some(ua.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words are the file's since the first Crake; one it doesn't know
    /// (a newer Crake's) is a quiet notification, and the file's other
    /// preferences stay.
    #[test]
    fn how_a_routed_host_is_told_reads_every_files_word() {
        let read = |word: &str| -> Prefs {
            let file = format!(r#"{{"notify":"{word}","hide_hosts":true}}"#);
            serde_json::from_str(&file).expect("read")
        };
        assert_eq!(read("none").notify, Notify::Nothing);
        assert_eq!(read("quiet").notify, Notify::Quiet);
        assert_eq!(read("discreet").notify.word(), "discreet");
        assert_eq!(read("crex").notify, Notify::Crex);
        let later = read("a word from later");
        assert_eq!(later.notify, Notify::Quiet);
        assert!(later.hide_hosts);
        let written = serde_json::to_value(Notify::Crex).expect("written");
        assert_eq!(written, "crex");
    }

    /// A second tunnel to a gateway trusted before asked about the same
    /// certificate again when one address had "https://" and one hadn't
    /// (the journey, 2026-12-31). Another port or path is another gateway.
    #[test]
    fn a_gateway_is_known_with_https_and_without() {
        let file = r#"{"user_agents": {"https://vpn.acme.example/": "AnyConnect"}}"#;
        let prefs: Prefs = serde_json::from_str(file).unwrap();
        let knows = |written: &str| prefs.user_agents.contains_key(&written.into());
        assert!(knows("vpn.acme.example") && knows("https://vpn.acme.example"));
        assert!(!knows("vpn.acme.example:8443") && !knows("vpn.acme.example/staff"));
    }

    /// Windows sets neither XDG_STATE_HOME nor HOME: until 2026-12-06 the
    /// app's file had no place there, and every start forgot the trusted
    /// certificates, the "Got it"s and Settings' choices (the user's VM).
    #[test]
    fn on_windows_the_file_is_in_local_app_data() {
        let local = PathBuf::from(r"C:\Users\jana\AppData\Local");
        let windows = Dirs {
            local_app_data: Some(local.clone()),
            ..Dirs::default()
        };
        assert_eq!(
            windows.file(true),
            Some(local.join("Crake").join("app.json"))
        );
        // A HOME from Git Bash doesn't move it.
        let both = Dirs {
            home: Some("/c/Users/jana".into()),
            ..windows
        };
        assert_eq!(both.file(true), Some(local.join("Crake").join("app.json")));
        let unix = Dirs {
            home: Some("/home/jana".into()),
            ..Dirs::default()
        };
        assert_eq!(
            unix.file(false),
            Some(PathBuf::from("/home/jana/.local/state/crake/app.json"))
        );
        let xdg = Dirs {
            xdg_state: Some("/s".into()),
            ..unix
        };
        assert_eq!(xdg.file(false), Some(PathBuf::from("/s/crake/app.json")));
    }

    #[test]
    fn the_notice_shows_until_dismissed() {
        let mut p = Prefs::default();
        assert_eq!(p.acting_as("acme", "vpn.acme.example"), None);
        p.user_agents
            .insert("vpn.acme.example".into(), "AnyConnect".into());
        assert_eq!(p.acting_as("acme", "vpn.acme.example"), Some("AnyConnect"));
        p.dismissed.insert("anyconnect:acme".into());
        assert_eq!(p.acting_as("acme", "vpn.acme.example"), None);
        let back: Prefs = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
        assert_eq!(back, p);
    }
}
