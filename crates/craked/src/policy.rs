//! Managed (IT) profiles: read-only tunnels from `/etc/crake/managed.d/*.toml`
//! and the learning policy that comes with them (CLAUDE.md, Managed profiles).
//!
//! ```toml
//! display_name = "ACME"
//! organisation = "ACME IT"          # who decides; default "<name> IT"
//! gateway = "vpn.acme.example"
//! protocol = "anyconnect"
//! group = "Employees"               # optional, --authgroup
//! sign_in = "browser"               # browser | password | certificate
//! learn = ["*.acme.internal", "10.40.0.0/16"]
//! # or: full_tunnel = true
//! ```
//!
//! An OpenVPN tunnel names its profile instead of a gateway (beside the
//! file, or a whole path), read against the same allowlist as one imported
//! in the app; the gateway is the one it names:
//!
//! ```toml
//! display_name = "Initech"
//! protocol = "openvpn"
//! profile = "initech.ovpn"
//! learn = ["*.initech.internal"]
//! ```
//!
//! An IPsec (IKEv2) tunnel names the gateway's pre-shared key in a file of
//! its own (one line, root's alone: a key others can read is refused), and
//! signs in with the user's password; its domains are `dns_domains`, since
//! an IPsec gateway hands over none:
//!
//! ```toml
//! display_name = "Nordbank"
//! protocol = "ipsec"
//! gateway = "vpn.nordbank.example"
//! gateway_id = "vpn.nordbank.example"   # its IKE identity; any, when unset
//! gateway_key_file = "nordbank.key"
//! dns_domains = ["nordbank.internal"]
//! learn = ["*.nordbank.internal"]
//! ```
//!
//! The user can switch a managed tunnel on and off, but can't edit it or
//! widen its scope: hosts outside `learn` are never sent through it, by
//! learning or by hand.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::added::What;
use crate::config::{Protocol, TunnelConfig};
use crate::hosts::Target;
use crate::pattern::{Entry, Pattern};
use crate::settings::Never;

/// What may go through a tunnel.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Learning {
    /// The user's own tunnel (or IT left it open): anything that needs it.
    #[default]
    Anything,
    /// Only names these take ("**.acme.internal", "git.acme.com") and
    /// addresses inside these networks.
    Only {
        names: Vec<Entry>,
        nets: Vec<Target>,
        /// But never these ("Never send through Nordbank"); none in IT's.
        except: Never,
    },
    /// Everything goes through; nothing to learn.
    FullTunnel,
}

impl Learning {
    /// May `addr` (known as `name`, if a name is known) go through?
    pub fn allows(&self, name: Option<&str>, addr: impl Into<std::net::IpAddr>) -> bool {
        let addr = addr.into();
        match self {
            Self::Anything => true,
            Self::FullTunnel => false,
            Self::Only {
                names,
                nets,
                except,
            } => {
                let listed = nets.iter().any(|n| n.contains(addr))
                    || name.is_some_and(|n| names.iter().any(|e| e.takes(n)));
                listed && !except.covers(name, addr)
            }
        }
    }

    /// Whether `name` is one you left out of the list.
    pub fn leaves_out(&self, name: &str) -> bool {
        matches!(self, Self::Only { except, .. } if except.lists(name))
    }

    /// May a whole network (or host) be pinned? Only inside the scope's networks.
    pub fn allows_target(&self, t: Target) -> bool {
        match self {
            Self::Anything => true,
            Self::FullTunnel => false,
            Self::Only { nets, .. } => nets
                .iter()
                .any(|n| n.prefix_len() <= t.prefix_len() && n.contains(t.addr())),
        }
    }

    /// May `what` be added? A name whose addresses may be inside the scope's
    /// networks too: each address is checked as it's found.
    pub fn allows_added(&self, what: &What) -> bool {
        let Self::Only { names, nets, .. } = self else {
            return *self == Self::Anything;
        };
        match what {
            What::Target(target) => self.allows_target(*target),
            What::Name(name) => !nets.is_empty() || names.iter().any(|e| e.takes(name.as_str())),
            // Each name is checked as it's found.
            What::Like(pattern) => {
                !nets.is_empty() || names.iter().any(|e| e.meets(pattern.domain()))
            }
        }
    }
}

/// What a list allows, in a few words: "*.acme.internal and 10.40.0.0/16".
pub fn scope(names: &[Entry], nets: &[Target]) -> String {
    let names = names.iter().map(Entry::to_string);
    // practices-allow types: the entries as they're read out in one sentence
    let all: Vec<String> = names.chain(nets.iter().map(Target::to_string)).collect();
    match all.as_slice() {
        [] => "nothing".into(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// A managed tunnel: who decides, what they allow, and where it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Managed {
    pub file: PathBuf,
    /// "ACME IT".
    pub organisation: String,
    pub learning: Learning,
    /// How IT expects sign-in to go: "browser", "password" or "certificate".
    pub sign_in: Option<String>,
}

impl Managed {
    /// What IT wrote as `*.x` alone: until 0.20.0 every name under x, now
    /// one part (`crate::stars`; IT's files aren't Crake's to rewrite).
    pub fn one_part_now(&self) -> Vec<&Pattern> {
        let Learning::Only { names, .. } = &self.learning else {
            return Vec::new();
        };
        names
            .iter()
            .filter_map(|e| match e {
                Entry::Like(p) => Some(p),
                Entry::Name(_) => None,
            })
            .filter(|p| {
                p.to_string()
                    .strip_prefix("*.")
                    .is_some_and(|rest| !rest.contains('*'))
            })
            .collect()
    }

    /// The panel's policy line (design/screens/tray-panel.html).
    pub fn describe(&self, label: &str) -> String {
        let org = &self.organisation;
        match &self.learning {
            Learning::Anything => format!("{org} lets Crake learn what needs {label}"),
            Learning::Only { names, nets, .. } => {
                format!("{org} allows learning for {}", scope(names, nets))
            }
            Learning::FullTunnel => {
                format!("Full tunnel required by {org}. Crake won\u{2019}t learn here.")
            }
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ManagedFile {
    /// Defaults to the file's name ("acme.toml" → "acme").
    name: Option<String>,
    display_name: Option<String>,
    organisation: Option<String>,
    /// Not for OpenVPN, whose profile names it.
    gateway: Option<String>,
    #[serde(default = "anyconnect")]
    protocol: Protocol,
    /// OpenVPN's profile: beside this file, or a whole path.
    profile: Option<PathBuf>,
    /// IPsec's pre-shared key: a file of one line beside this one (or a
    /// whole path), root's alone.
    gateway_key_file: Option<PathBuf>,
    /// IPsec: the gateway's IKE identity.
    gateway_id: Option<String>,
    group: Option<String>,
    user: Option<String>,
    sign_in: Option<String>,
    /// A certificate for sign-in (a file or a pkcs11: URI).
    certificate: Option<String>,
    #[serde(default)]
    dns_domains: Vec<String>,
    #[serde(default)]
    learn: Vec<String>,
    #[serde(default)]
    full_tunnel: bool,
    /// Passed to openconnect as they are, e.g. `--useragent=...`.
    #[serde(default)]
    extra_args: Vec<String>,
}

fn anyconnect() -> Protocol {
    Protocol::Anyconnect
}

/// One managed profile.
pub fn load_file(path: &Path) -> Result<TunnelConfig> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let f: ManagedFile =
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
    let name = match f.name.clone() {
        Some(n) => n,
        None => path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_owned(),
    };
    let learning = if f.full_tunnel {
        if !f.learn.is_empty() {
            bail!(
                "{}: full_tunnel and learn can't both be set",
                path.display()
            );
        }
        Learning::FullTunnel
    } else if f.learn.is_empty() {
        Learning::Anything
    } else {
        let (mut names, mut nets) = (Vec::new(), Vec::new());
        for item in &f.learn {
            if let Ok(t) = item.parse::<Target>() {
                nets.push(t);
            } else if let Some(entry) = Entry::read(item) {
                names.push(entry);
            } else {
                bail!(
                    "{}: {item:?} is neither a name nor a network",
                    path.display()
                );
            }
        }
        Learning::Only {
            names,
            nets,
            except: Never::default(),
        }
    };
    if let Some(s) = &f.sign_in
        && !["browser", "password", "certificate"].contains(&s.as_str())
    {
        bail!(
            "{}: sign_in must be browser, password or certificate",
            path.display()
        );
    }
    let display = f.display_name.clone().unwrap_or_else(|| name.clone());
    let (gateway, profile) = gateway_of(path, &f, &display)?;
    let gateway_key_file = ipsec_key_of(path, &f)?;
    let mut auth_args = Vec::new();
    if let Some(g) = &f.group {
        auth_args.push(format!("--authgroup={g}"));
    }
    if let Some(c) = &f.certificate {
        auth_args.push(format!("--certificate={c}"));
    }
    if f.sign_in.as_deref() == Some("browser") {
        auth_args.push(format!("--external-browser={}", crake_proto::BROWSER));
    }
    Ok(TunnelConfig {
        name,
        display_name: f.display_name,
        gateway,
        protocol: f.protocol,
        user: f.user,
        passwd_file: None,
        dns_domains: f.dns_domains,
        auth_args,
        extra_args: f.extra_args,
        profile,
        gateway_key_file,
        gateway_id: f.gateway_id,
        managed: Some(Managed {
            file: path.to_owned(),
            organisation: f.organisation.unwrap_or_else(|| format!("{display} IT")),
            learning,
            sign_in: f.sign_in,
        }),
        own: None,
    })
}

/// An IPsec tunnel's key file, beside the managed file or a whole path:
/// read and checked now (one Crake can't use is refused here, with the
/// file), and again at each start. Nothing of IPsec's for the others.
fn ipsec_key_of(path: &Path, f: &ManagedFile) -> Result<Option<PathBuf>> {
    if f.protocol != Protocol::Ipsec {
        if f.gateway_key_file.is_some() || f.gateway_id.is_some() {
            bail!(
                "{}: gateway_key_file and gateway_id are for IPsec tunnels",
                path.display()
            );
        }
        return Ok(None);
    }
    if f.sign_in.as_deref().is_some_and(|s| s != "password") {
        bail!(
            "{}: an IPsec tunnel signs in with a username and password (sign_in = \"password\")",
            path.display()
        );
    }
    if f.certificate.is_some() || f.group.is_some() || !f.extra_args.is_empty() {
        bail!(
            "{}: certificate, group and extra_args aren't for IPsec tunnels",
            path.display()
        );
    }
    let Some(file) = &f.gateway_key_file else {
        bail!(
            "{}: an IPsec tunnel names the gateway's key (gateway_key_file = \"{}.key\")",
            path.display(),
            path.file_stem().and_then(|s| s.to_str()).unwrap_or("its")
        );
    };
    let file = path.parent().unwrap_or(Path::new(".")).join(file);
    crate::ipsec::key_from_file(&file, f.gateway_id.as_deref())?;
    Ok(Some(file))
}

/// A managed tunnel's gateway, and an OpenVPN tunnel's profile (read and
/// checked now: one Crake can't run is refused here, with the file).
fn gateway_of(path: &Path, f: &ManagedFile, display: &str) -> Result<(String, Option<PathBuf>)> {
    if f.protocol != Protocol::Openvpn {
        if f.profile.is_some() {
            bail!("{}: a profile is for OpenVPN tunnels", path.display());
        }
        let gateway = f
            .gateway
            .clone()
            .ok_or_else(|| anyhow::anyhow!("{}: no gateway", path.display()))?;
        return Ok((gateway, None));
    }
    let Some(profile) = &f.profile else {
        bail!(
            "{}: an OpenVPN tunnel names its profile (profile = \"{}.ovpn\")",
            path.display(),
            path.file_stem().and_then(|s| s.to_str()).unwrap_or("its")
        );
    };
    let profile = path.parent().unwrap_or(Path::new(".")).join(profile);
    let text = std::fs::read_to_string(&profile)
        .with_context(|| format!("reading {}", profile.display()))?;
    let checked = crake_proto::openvpn_profile::check(&text)
        .map_err(|r| anyhow::anyhow!("{}: {}", profile.display(), r.said(display)))?;
    Ok((f.gateway.clone().unwrap_or(checked.remote), Some(profile)))
}

/// Every `*.toml` in the directory, in name order. A broken file is skipped
/// (and reported); it doesn't take the others down.
pub fn load_dir(dir: &Path) -> Vec<Result<TunnelConfig>> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    files.sort();
    files.iter().map(|p| load_file(p)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
        let p = dir.join(name);
        std::fs::write(&p, text).unwrap();
        p
    }

    #[cfg(unix)]
    /// IT's key file, root's alone.
    fn key(dir: &Path, name: &str, mode: u32) -> PathBuf {
        use std::os::unix::fs::PermissionsExt as _;
        let p = write(dir, name, "hunter2hunter2\n");
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(mode)).unwrap();
        p
    }

    #[cfg(unix)]
    #[test]
    fn an_ipsec_tunnel_names_its_key_beside_it() {
        let dir = tempfile::tempdir().unwrap();
        key(dir.path(), "nordbank.key", 0o600);
        let file = write(
            dir.path(),
            "nordbank.toml",
            "display_name = \"Nordbank\"\nprotocol = \"ipsec\"\ngateway = \"vpn.nordbank.example\"\n\
             gateway_id = \"vpn.nordbank.example\"\ngateway_key_file = \"nordbank.key\"\n\
             user = \"alice\"\ndns_domains = [\"nordbank.internal\"]\nlearn = [\"*.nordbank.internal\"]\n",
        );
        let t = load_file(&file).unwrap();
        assert_eq!(t.protocol, Protocol::Ipsec);
        assert_eq!(t.gateway_key_file, Some(dir.path().join("nordbank.key")));
        assert_eq!(t.gateway_id.as_deref(), Some("vpn.nordbank.example"));
        assert_eq!(t.dns_domains, ["nordbank.internal"]);
        let secret = crate::ipsec::key_from_file(
            t.gateway_key_file.as_ref().unwrap(),
            t.gateway_id.as_deref(),
        )
        .unwrap();
        assert_eq!(secret.key.as_deref(), Some("hunter2hunter2"));
    }

    #[cfg(unix)]
    #[test]
    fn an_ipsec_key_others_can_read_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        key(dir.path(), "nordbank.key", 0o644);
        let file = write(
            dir.path(),
            "nordbank.toml",
            "protocol = \"ipsec\"\ngateway = \"vpn.nordbank.example\"\ngateway_key_file = \"nordbank.key\"\n",
        );
        let e = format!("{:#}", load_file(&file).unwrap_err());
        assert!(e.contains("can be read by others"), "{e}");
    }

    #[cfg(unix)]
    #[test]
    fn an_ipsec_tunnel_needs_a_key_and_a_password_sign_in() {
        let dir = tempfile::tempdir().unwrap();
        key(dir.path(), "k.key", 0o600);
        for (text, said) in [
            (
                "protocol = \"ipsec\"\ngateway = \"vpn.nordbank.example\"\n",
                "names the gateway's key",
            ),
            (
                "protocol = \"ipsec\"\ngateway = \"g\"\ngateway_key_file = \"k.key\"\nsign_in = \"browser\"\n",
                "username and password",
            ),
            (
                "protocol = \"ipsec\"\ngateway = \"g\"\ngateway_key_file = \"k.key\"\ngroup = \"Staff\"\n",
                "aren't for IPsec",
            ),
            (
                "gateway = \"g\"\ngateway_key_file = \"k.key\"\n",
                "are for IPsec tunnels",
            ),
        ] {
            let file = write(dir.path(), "t.toml", text);
            let e = format!("{:#}", load_file(&file).unwrap_err());
            assert!(e.contains(said), "{text}: {e}");
        }
    }

    #[test]
    fn an_openvpn_tunnel_names_its_profile() {
        let dir = tempfile::tempdir().unwrap();
        write(
            dir.path(),
            "initech.ovpn",
            "client\ndev tun\nremote vpn.initech.example 1194\nauth-user-pass\n<ca>\nx\n</ca>\n",
        );
        let p = write(
            dir.path(),
            "initech.toml",
            "display_name = \"Initech\"\nprotocol = \"openvpn\"\nprofile = \"initech.ovpn\"\nlearn = [\"10.40.0.0/16\"]\n",
        );
        let t = load_file(&p).unwrap();
        assert_eq!(t.gateway, "vpn.initech.example", "the profile's gateway");
        assert_eq!(
            t.profile.as_deref(),
            Some(dir.path().join("initech.ovpn").as_path())
        );
        assert!(t.managed.is_some());
        // Without one, or with one Crake won't run: refused, saying why.
        let none = write(dir.path(), "globex.toml", "protocol = \"openvpn\"\n");
        let why = load_file(&none).unwrap_err().to_string();
        assert!(
            why.contains("names its profile (profile = \"globex.ovpn\")"),
            "{why}"
        );
        write(
            dir.path(),
            "bad.ovpn",
            "client\nremote vpn.bad.example\nplugin x.so\n",
        );
        let bad = write(
            dir.path(),
            "bad.toml",
            "protocol = \"openvpn\"\nprofile = \"bad.ovpn\"\n",
        );
        let why = format!("{:#}", load_file(&bad).unwrap_err());
        assert!(why.contains("bad.ovpn") && why.contains("plugin"), "{why}");
        // A profile is OpenVPN's alone; another protocol needs a gateway.
        let mixed = write(
            dir.path(),
            "mixed.toml",
            "gateway = \"g\"\nprofile = \"initech.ovpn\"\n",
        );
        assert!(load_file(&mixed).is_err());
        assert!(load_file(&write(dir.path(), "empty.toml", "\n")).is_err());
    }

    #[test]
    fn reads_a_managed_profile() {
        let dir = tempfile::tempdir().unwrap();
        let p = write(
            dir.path(),
            "acme.toml",
            r#"
            display_name = "ACME"
            gateway = "vpn.acme.example"
            group = "Employees"
            sign_in = "browser"
            learn = ["*.acme.internal", "10.40.0.0/16"]
            "#,
        );
        let t = load_file(&p).unwrap();
        assert_eq!(t.name, "acme");
        assert_eq!(
            t.auth_args,
            [
                "--authgroup=Employees".to_owned(),
                format!("--external-browser={}", crake_proto::BROWSER)
            ]
        );
        let m = t.managed.unwrap();
        assert_eq!(
            m.describe("ACME"),
            "ACME IT allows learning for *.acme.internal and 10.40.0.0/16"
        );
        let full = write(
            dir.path(),
            "globex.toml",
            "display_name = \"Globex\"\ngateway = \"vpn.globex.example\"\nfull_tunnel = true\n",
        );
        assert_eq!(
            load_file(&full)
                .unwrap()
                .managed
                .unwrap()
                .describe("Globex"),
            "Full tunnel required by Globex IT. Crake won\u{2019}t learn here."
        );
        write(dir.path(), "broken.toml", "gateway = 3\n");
        write(dir.path(), "notes.txt", "not a profile\n");
        let all = load_dir(dir.path());
        assert_eq!(all.len(), 3);
        assert!(all[1].is_err(), "broken.toml, in name order");
        assert!(
            load_file(&write(
                dir.path(),
                "both.toml",
                "gateway = \"g\"\nfull_tunnel = true\nlearn = [\"*.a.b\"]\n"
            ))
            .is_err()
        );
    }

    #[test]
    fn the_scope_decides_what_may_go_through() {
        let l = Learning::Only {
            names: ["*.acme.internal", "**.globex.internal", "git.acme.com"]
                .map(|e| Entry::read(e).unwrap())
                .into(),
            nets: vec!["10.40.0.0/16".parse().unwrap()],
            except: Never::of(&["nina.acme.internal".into(), "10.40.9.0/24".into()]),
        };
        let ip = |s: &str| s.parse::<std::net::Ipv4Addr>().unwrap();
        let named = |n: &str| l.allows(Some(n), ip("172.16.0.9"));
        assert!(named("jira.acme.internal"));
        // Left out by its name, whatever its address, or by its address.
        assert!(!named("nina.acme.internal"));
        assert!(!l.allows(Some("nina.acme.internal"), ip("10.40.1.10")));
        assert!(!l.allows(Some("jira.acme.internal"), ip("10.40.9.1")));
        assert!(l.leaves_out("nina.acme.internal") && !l.leaves_out("jira.acme.internal"));
        assert!(named("GIT.acme.com."));
        // One star is one part (since 2026-12-02), two any number, none too.
        assert!(!named("a.jira.acme.internal"));
        assert!(!named("acme.internal"));
        assert!(!named("evil-acme.internal"));
        assert!(named("globex.internal") && named("a.b.globex.internal"));
        assert!(l.allows(None, ip("10.40.3.4")));
        assert!(!l.allows(None, ip("10.41.0.1")));
        assert!(l.allows_target("10.40.8.0/24".parse().unwrap()));
        assert!(
            !l.allows_target("10.0.0.0/8".parse().unwrap()),
            "no widening"
        );
        assert!(!Learning::FullTunnel.allows(None, ip("10.40.3.4")));
        assert!(Learning::Anything.allows(None, ip("10.40.3.4")));
    }
}
