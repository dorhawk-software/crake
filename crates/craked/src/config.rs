use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use crake_proto::{DEFAULT_HOOK_PATH, DEFAULT_HOOK_SOCKET, LOG_PATH, STATE_DIR, valid_tunnel_name};
use serde::Deserialize;

#[cfg(unix)]
pub const DEFAULT_CONFIG: &str = "/etc/crake/craked.toml";
#[cfg(windows)]
pub const DEFAULT_CONFIG: &str = r"C:\ProgramData\Crake\craked.toml";

/// IT's managed tunnels.
#[cfg(unix)]
const MANAGED_DIR: &str = "/etc/crake/managed.d";
#[cfg(windows)]
const MANAGED_DIR: &str = r"C:\ProgramData\Crake\managed.d";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default = "default_hook_path")]
    pub hook_path: PathBuf,
    #[serde(default = "default_hook_socket")]
    pub hook_socket: PathBuf,
    #[serde(default = "default_openconnect")]
    pub openconnect: PathBuf,
    #[serde(default = "default_openvpn")]
    pub openvpn: PathBuf,
    /// strongSwan's charon, for IPsec tunnels (`crate::ipsec::charon`).
    #[serde(default = "default_charon")]
    pub charon: PathBuf,
    /// The systemd unit that runs it, when there is one: the package's
    /// crake-charon.service, named by craked.service
    /// (`CRAKE_CHARON_UNIT`), gives charon a /run of its own. Without one
    /// craked runs charon itself.
    #[serde(default = "default_charon_unit")]
    pub charon_unit: Option<String>,
    /// Append-only JSON lines.
    #[serde(default = "default_log_path")]
    pub log_path: PathBuf,
    /// Pinned and learned hosts per tunnel.
    #[serde(default = "default_state_path")]
    pub state_path: PathBuf,
    /// A learned host goes direct again after this many days without traffic.
    #[serde(default = "default_expiry_days")]
    pub learned_expiry_days: u64,
    /// Try connections that get no answer (or are refused) through the tunnels.
    #[serde(default = "yes")]
    pub probing: bool,
    /// Seconds to wait for an answer before probing: 1, 2, 3 or 5.
    #[serde(default = "default_probe_wait")]
    pub probe_wait_secs: u64,
    /// How often each connected tunnel's DNS is asked whether it still
    /// answers (7h; two silences in a row are an outage). Tests make it
    /// short: at 30 s one outage scenario took 3 minutes of CI's Windows.
    #[serde(default = "default_dns_check")]
    pub dns_check_secs: u64,
    /// Hold the first SYN of a new connection to race direct against the
    /// tunnels, so even the first connection is routed (Linux only).
    #[serde(default = "yes")]
    pub race_first_syn: bool,
    /// Never send these through any tunnel (hosts or networks).
    #[serde(default)]
    pub never: Vec<crate::hosts::Target>,
    /// Register tunnel DNS with systemd-resolved (off where there is none, e.g. tests).
    #[serde(default = "yes")]
    pub use_resolved: bool,
    /// Set to false to run without touching interfaces (development, tests).
    #[serde(default = "yes")]
    pub apply_network: bool,
    /// Read-only tunnels from IT (`policy`), one `*.toml` each.
    #[serde(default = "default_managed_dir")]
    pub managed_dir: PathBuf,
    #[serde(default, rename = "tunnel")]
    pub tunnels: Vec<TunnelConfig>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Anyconnect,
    Gp,
    Pulse,
    Nc,
    Fortinet,
    F5,
    Array,
    /// An OpenVPN 3 profile (the gateway field is its name): the app runs
    /// the session; craked routes through its device.
    Openvpn3,
    /// A profile craked runs with the `openvpn` program (`crate::openvpn`;
    /// the gateway field is the gateway it names).
    Openvpn,
    /// IPsec (IKEv2), with craked's own strongSwan charon (`crate::ipsec`).
    Ipsec,
    /// Another machine where the company's VPN client runs (a container or
    /// a virtual machine): the app starts Crake's helper there and hands
    /// craked its stream (`crate::link`, `Manager::link`).
    Link,
}

impl std::str::FromStr for Protocol {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        Ok(match s {
            "anyconnect" => Self::Anyconnect,
            "gp" => Self::Gp,
            "pulse" => Self::Pulse,
            "nc" => Self::Nc,
            "fortinet" => Self::Fortinet,
            "f5" => Self::F5,
            "array" => Self::Array,
            "openvpn3" => Self::Openvpn3,
            "openvpn" => Self::Openvpn,
            "ipsec" => Self::Ipsec,
            // practices-allow types: the config file's own word for the protocol
            "link" => Self::Link,
            other => bail!("{other:?} isn't a protocol Crake speaks"),
        })
    }
}

impl Protocol {
    /// Switched on from the app only: an OpenVPN 3 session is the user's,
    /// and another machine's helper is reached by the app.
    pub fn started_by_the_app(self) -> bool {
        matches!(self, Self::Openvpn3 | Self::Link)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Anyconnect => "anyconnect",
            Self::Gp => "gp",
            Self::Pulse => "pulse",
            Self::Nc => "nc",
            Self::Fortinet => "fortinet",
            Self::F5 => "f5",
            Self::Array => "array",
            Self::Openvpn3 => "openvpn3",
            Self::Openvpn => "openvpn",
            Self::Ipsec => "ipsec",
            Self::Link => "link",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TunnelConfig {
    /// `[a-z0-9-]`, at most 9 characters. Becomes the interface `crake-<name>`.
    pub name: String,
    pub display_name: Option<String>,
    pub gateway: String,
    #[serde(default = "default_protocol")]
    pub protocol: Protocol,
    pub user: Option<String>,
    /// Root-only file whose first line is fed to openconnect's password prompt.
    /// Sign-in proper (browser, OTP, keyring) arrives with the UI.
    pub passwd_file: Option<PathBuf>,
    /// Extra domains whose names belong to this tunnel, on top of what the
    /// gateway pushes.
    #[serde(default)]
    pub dns_domains: Vec<String>,
    /// Arguments for sign-in only, e.g. `--certificate=...`.
    #[serde(default)]
    pub auth_args: Vec<String>,
    /// Arguments for both sign-in and the connection, e.g. `--useragent=...`.
    #[serde(default)]
    pub extra_args: Vec<String>,
    /// An OpenVPN tunnel's profile, where it isn't craked's own copy (one
    /// added in the app is kept in `profiles/`): IT's, beside its managed
    /// file, or one craked.toml names. Read and checked at each start.
    #[serde(default)]
    pub profile: Option<PathBuf>,
    /// An IPsec tunnel's pre-shared key, where it isn't craked's own copy
    /// (one added in the app is kept in `profiles/`): a file of one line,
    /// root's alone, beside IT's managed file or where craked.toml says.
    /// Read at each start.
    #[serde(default)]
    pub gateway_key_file: Option<PathBuf>,
    /// The IPsec gateway's IKE identity, with `gateway_key_file` (any, when unset).
    #[serde(default)]
    pub gateway_id: Option<String>,
    /// Set for tunnels from `managed_dir`: who decides, and what may go through.
    #[serde(skip)]
    pub managed: Option<crate::policy::Managed>,
    /// Set for tunnels added in the app (`own`): the user may change them.
    #[serde(skip)]
    pub own: Option<crate::own::OwnTunnel>,
}

impl TunnelConfig {
    /// A tunnel to `gateway` with nothing else set.
    pub fn new(name: &str, gateway: &str, protocol: Protocol) -> Self {
        Self {
            name: name.to_owned(),
            display_name: None,
            gateway: gateway.to_owned(),
            protocol,
            user: None,
            passwd_file: None,
            dns_domains: Vec::new(),
            auth_args: Vec::new(),
            extra_args: Vec::new(),
            profile: None,
            gateway_key_file: None,
            gateway_id: None,
            managed: None,
            own: None,
        }
    }

    pub fn display(&self) -> &str {
        self.display_name.as_deref().unwrap_or(&self.name)
    }

    /// What may go through this tunnel.
    pub fn learning(&self) -> crate::policy::Learning {
        if let Some(m) = &self.managed {
            return m.learning.clone();
        }
        self.own.as_ref().map(|o| o.learning()).unwrap_or_default()
    }

    /// What the user may send through it by hand: IT's scope binds that
    /// too; their own list is only about what Crake learns.
    pub fn by_hand(&self) -> crate::policy::Learning {
        use crate::policy::Learning;
        match (self.learning(), &self.managed) {
            (Learning::Only { .. }, None) => Learning::Anything,
            (learning, _) => learning,
        }
    }

    /// "Ask me first": Crake finds what needs it, then asks before routing.
    pub fn asks(&self) -> bool {
        self.own
            .as_ref()
            .is_some_and(|o| o.mode == crate::own::Mode::Ask)
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let mut cfg: Config =
            toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
        cfg.add_managed();
        cfg.validate()?;
        Ok(cfg)
    }

    /// With no craked.toml (Windows' and macOS' installers ship none): the
    /// defaults, and IT's tunnels all the same (until 2026-10-20 they
    /// were read only with a craked.toml, so IT's files did nothing there).
    pub fn without_file() -> Self {
        let mut cfg = Self::default();
        cfg.add_managed();
        cfg
    }

    /// IT's tunnels come first (their order is the try order); one of the
    /// user's own with the same name gives way.
    pub fn add_managed(&mut self) {
        let mut managed = Vec::new();
        for t in crate::policy::load_dir(&self.managed_dir) {
            match t {
                Ok(t) if valid_tunnel_name(&t.name) => managed.push(t),
                Ok(t) => tracing::error!(
                    "managed tunnel {:?}: names are 1-9 characters of a-z, 0-9 and '-'",
                    t.name
                ),
                Err(e) => tracing::error!("skipping a managed profile: {e:#}"),
            }
        }
        self.tunnels.retain(|t| {
            let shadowed = managed.iter().any(|m| m.name == t.name);
            if shadowed {
                tracing::warn!(
                    "tunnel {:?} is managed by IT; your own is set aside",
                    t.name
                );
            }
            !shadowed
        });
        managed.append(&mut self.tunnels);
        self.tunnels = managed;
    }

    pub fn validate(&self) -> Result<()> {
        if self.tunnels.len() > crate::routing::MAX_TUNNELS {
            bail!("at most {} tunnels", crate::routing::MAX_TUNNELS);
        }
        if !PROBE_WAITS.contains(&self.probe_wait_secs) {
            bail!("probe_wait_secs must be 1, 2, 3 or 5");
        }
        if !(1..=MAX_DAYS).contains(&self.learned_expiry_days) {
            bail!("learned_expiry_days must be between 1 and 365");
        }
        let mut seen = std::collections::HashSet::new();
        for t in &self.tunnels {
            if !valid_tunnel_name(&t.name) {
                bail!(
                    "tunnel name {:?} must be 1-9 characters of a-z, 0-9 and '-'",
                    t.name
                );
            }
            if !seen.insert(&t.name) {
                bail!("tunnel {:?} is defined twice", t.name);
            }
            if let Some(d) = t.dns_domains.iter().find(|d| !crate::dns::valid_domain(d)) {
                bail!("tunnel {:?}: {d:?} is not a domain", t.name);
            }
            if t.gateway.is_empty() || t.gateway.starts_with('-') {
                bail!("tunnel {:?} has an invalid gateway", t.name);
            }
            // Its key: a file craked.toml names (the app's are kept apart).
            if t.protocol == Protocol::Ipsec && t.own.is_none() && t.gateway_key_file.is_none() {
                bail!(
                    "tunnel {:?}: an IPsec tunnel names the gateway's key (gateway_key_file)",
                    t.name
                );
            }
        }
        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hook_path: default_hook_path(),
            hook_socket: default_hook_socket(),
            openconnect: default_openconnect(),
            openvpn: default_openvpn(),
            charon: default_charon(),
            charon_unit: default_charon_unit(),
            log_path: default_log_path(),
            state_path: default_state_path(),
            learned_expiry_days: default_expiry_days(),
            probing: true,
            race_first_syn: true,
            probe_wait_secs: default_probe_wait(),
            dns_check_secs: default_dns_check(),
            never: Vec::new(),
            use_resolved: true,
            apply_network: true,
            managed_dir: default_managed_dir(),
            tunnels: Vec::new(),
        }
    }
}

fn default_hook_path() -> PathBuf {
    DEFAULT_HOOK_PATH.into()
}
fn default_hook_socket() -> PathBuf {
    DEFAULT_HOOK_SOCKET.into()
}
/// openconnect on PATH; on Windows, the copy Crake ships beside craked;
/// on macOS, Homebrew's (launchd's PATH has no Homebrew).
fn default_openconnect() -> PathBuf {
    if cfg!(windows)
        && let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        return dir.join("openconnect").join("openconnect.exe");
    }
    if cfg!(target_os = "macos")
        && let Some(found) = [
            "/opt/homebrew/bin/openconnect",
            "/usr/local/bin/openconnect",
        ]
        .iter()
        .map(PathBuf::from)
        .find(|p| p.exists())
    {
        return found;
    }
    "openconnect".into()
}
/// openvpn on PATH (Debian puts it in /usr/sbin, which a service's PATH
/// has); on Windows, the copy Crake ships beside craked; on macOS,
/// Homebrew's.
fn default_openvpn() -> PathBuf {
    if cfg!(windows)
        && let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        return dir.join("openvpn").join("bin").join("openvpn.exe");
    }
    if cfg!(target_os = "macos")
        && let Some(found) = ["/opt/homebrew/sbin/openvpn", "/usr/local/sbin/openvpn"]
            .iter()
            .map(PathBuf::from)
            .find(|p| p.exists())
    {
        return found;
    }
    "openvpn".into()
}
/// The unit craked.service names for charon, if any.
fn default_charon_unit() -> Option<String> {
    std::env::var(CHARON_UNIT_ENV)
        .ok()
        .filter(|u| !u.is_empty())
}

/// Where craked.service names charon's unit.
const CHARON_UNIT_ENV: &str = "CRAKE_CHARON_UNIT";

/// Where each distribution puts strongSwan's charon: Debian and Ubuntu,
/// Fedora, Arch. The first that's there; Debian's when none is.
fn default_charon() -> PathBuf {
    [
        "/usr/lib/ipsec/charon",
        "/usr/libexec/strongswan/charon",
        "/usr/lib/strongswan/charon",
    ]
    .iter()
    .map(PathBuf::from)
    .find(|p| p.exists())
    .unwrap_or_else(|| "/usr/lib/ipsec/charon".into())
}
/// The service's own state folder, when the log or the hosts are kept in
/// it (not a development config's paths elsewhere): closed to all but the
/// service at start (`sys::create_private_dir`). Its log (which hosts were
/// reached, and when), the hosts it learned and the traffic it counted
/// are no one else's: until 2026-10-21 the folder was 0755 on Linux and
/// macOS, its files 0644, while Settings said the log was kept in your
/// home folder (Windows' was locked from 2026-10-18). The app never reads
/// them: everything it shows comes through the service.
pub fn own_state_dir(cfg: &Config) -> Option<&'static Path> {
    let dir = Path::new(STATE_DIR);
    (cfg.log_path.starts_with(dir) || cfg.state_path.starts_with(dir)).then_some(dir)
}

fn default_log_path() -> PathBuf {
    PathBuf::from(LOG_PATH)
}
fn default_state_path() -> PathBuf {
    PathBuf::from(STATE_DIR).join("hosts.json")
}
/// The waits for a direct answer to choose from, in seconds (Settings →
/// Learning), and the one used until one is chosen.
pub const PROBE_WAITS: [u64; 4] = [1, 2, 3, 5];
const PROBE_WAIT: u64 = 3;
/// Learned hosts unused this many days are forgotten, unless set otherwise.
const EXPIRY_DAYS: u64 = 7;
/// A number of days (forget after, keep the log): at most a year.
pub const MAX_DAYS: u64 = 365;
/// "Never": ten years.
pub const NEVER_DAYS: u64 = 3650;
/// The log is kept a month unless set otherwise.
/// A tunnel's DNS is asked every half minute whether it still answers.
pub const DNS_CHECK_SECS: u64 = 30;
pub const LOG_DAYS: u64 = 30;

fn default_managed_dir() -> PathBuf {
    MANAGED_DIR.into()
}
fn default_expiry_days() -> u64 {
    EXPIRY_DAYS
}
fn default_dns_check() -> u64 {
    DNS_CHECK_SECS
}
fn default_probe_wait() -> u64 {
    PROBE_WAIT
}
fn default_protocol() -> Protocol {
    Protocol::Anyconnect
}
fn yes() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_service_closes_its_own_folder_only() {
        let cfg = Config::default();
        assert_eq!(own_state_dir(&cfg), Some(Path::new(STATE_DIR)));
        // A development config's paths elsewhere: left as they are.
        let dev = Config {
            log_path: "/tmp/crake-dev/log".into(),
            state_path: "/tmp/crake-dev/hosts.json".into(),
            ..Config::default()
        };
        assert_eq!(own_state_dir(&dev), None);
    }

    #[test]
    fn parses_and_validates() {
        let cfg: Config = toml::from_str(
            r#"
            [[tunnel]]
            name = "acme"
            display_name = "ACME"
            gateway = "vpn.acme.example"
            "#,
        )
        .unwrap();
        cfg.validate().unwrap();
        assert_eq!(cfg.tunnels[0].protocol, Protocol::Anyconnect);
        assert_eq!(cfg.tunnels[0].display(), "ACME");
    }

    #[test]
    fn an_ipsec_tunnel_in_craked_toml_names_its_key() {
        let without: Config = toml::from_str(
            "[[tunnel]]\nname = \"nordbank\"\nprotocol = \"ipsec\"\ngateway = \"vpn.nordbank.example\"",
        )
        .unwrap();
        let e = without.validate().unwrap_err().to_string();
        assert!(e.contains("gateway_key_file"), "{e}");
        let with: Config = toml::from_str(
            "[[tunnel]]\nname = \"nordbank\"\nprotocol = \"ipsec\"\ngateway = \"vpn.nordbank.example\"\n\
             gateway_key_file = \"/etc/crake/nordbank.key\"\ngateway_id = \"vpn.nordbank.example\"",
        )
        .unwrap();
        with.validate().unwrap();
        assert_eq!(
            with.tunnels[0].gateway_id.as_deref(),
            Some("vpn.nordbank.example")
        );
    }

    #[test]
    fn rejects_bad_names_and_unknown_keys() {
        let bad: Config = toml::from_str("[[tunnel]]\nname = \"ACME\"\ngateway = \"x\"").unwrap();
        assert!(bad.validate().is_err());
        assert!(toml::from_str::<Config>("bogus = 1").is_err());
    }
}
