//! The machines the person's ssh settings name, for New tunnel's "Which
//! machine ssh reaches" (design/proposals/another-machine-vm.html, Q):
//! the `Host` lines of `~/.ssh/config` and the files it includes, without
//! a star, each as `ssh -G` resolves it (its address and the account it
//! signs in as). Read, never written. A host signed in to as `git`
//! (GitHub, GitLab) runs no commands, so it isn't offered. One whose
//! address is on one of this computer's own networks comes first: that is
//! where a virtual machine usually is.

use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::place::Host;

/// An IPv6 address's length in bits (unix only: Windows doesn't tell a
/// network here yet).
#[cfg(unix)]
const V6_BITS: u8 = 128;

/// How deep `Include` is followed, as ssh does (its READCONF_MAX_DEPTH).
const MAX_DEPTH: usize = 16;

/// The account a host that runs no commands is signed in to as.
const GIT: &str = "git";

/// A machine the person's ssh settings name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshHost {
    /// As the settings name it, and as ssh is given it.
    pub name: Host,
    /// `user@address`, as `ssh -G` resolves it.
    pub reaches: Reaches,
    /// Its address, when the settings give one as numbers.
    pub address: Option<IpAddr>,
    /// The address is on one of this computer's own networks.
    pub here: bool,
}

/// Where ssh signs in for a host: `user@address`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reaches(pub String);

/// The account ssh signs in as.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Account(pub(super) String);

/// The port ssh connects to.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Port(pub(super) u16);

/// A file an `Include` line names, a star allowed in its file name.
#[derive(Debug, PartialEq, Eq)]
struct Pattern(String);

/// The hosts the person's ssh settings name, those on this computer's
/// networks first; none when there are no settings.
pub fn read(program: &Path) -> Vec<SshHost> {
    let Some(home) = home() else {
        return Vec::new();
    };
    let names = names_in(&home, &home.join(".ssh").join("config"), 0);
    let mut hosts: Vec<SshHost> = names
        .iter()
        .filter_map(|name| resolve(program, name))
        .collect();
    hosts.sort_by_key(|h| !h.here);
    hosts
}

/// The person's home folder.
fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

/// The host names a settings file and what it includes name, in order,
/// each once; included files found from `home` as ssh finds them.
fn names_in(home: &Path, file: &Path, depth: usize) -> Vec<Host> {
    let Ok(text) = std::fs::read_to_string(file) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    for line in Line::all(&text) {
        let more = match line {
            Line::Host(found) => found,
            Line::Include(patterns) if depth < MAX_DEPTH => patterns
                .iter()
                .flat_map(|p| included(home, p))
                .flat_map(|f| names_in(home, &f, depth + 1))
                .collect(),
            Line::Include(_) | Line::Other => Vec::new(),
        };
        for name in more {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names
}

/// One line of an ssh settings file, as far as the hosts go.
#[derive(Debug, PartialEq, Eq)]
enum Line {
    /// The names a `Host` line gives without a star or a negation.
    Host(Vec<Host>),
    /// The files an `Include` line names.
    Include(Vec<Pattern>),
    Other,
}

impl Line {
    fn all(text: &str) -> impl Iterator<Item = Self> + '_ {
        text.lines().map(Self::read)
    }

    fn read(line: &str) -> Self {
        let line = line.trim();
        let (key, rest) = line
            .split_once(|c: char| c.is_whitespace() || c == '=')
            .unwrap_or((line, ""));
        let words = || {
            rest.trim_start_matches(|c: char| c.is_whitespace() || c == '=')
                .split_whitespace()
                .map(|w| w.trim_matches('"').to_owned())
        };
        match key.to_ascii_lowercase().as_str() {
            // practices-allow types: ssh's own keyword, as its settings write it
            "host" => Self::Host(
                words()
                    .filter(|w| !w.contains(['*', '?', '!']))
                    .map(Host)
                    .collect(),
            ),
            // practices-allow types: ssh's own keyword, as its settings write it
            "include" => Self::Include(words().map(Pattern).collect()),
            _ => Self::Other,
        }
    }
}

/// The files an `Include` pattern names: relative to `~/.ssh` unless it
/// starts at the root or the home folder; a star in the file's name.
fn included(home: &Path, Pattern(pattern): &Pattern) -> Vec<PathBuf> {
    let path = match pattern.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        // An absolute pattern replaces what it's joined to.
        None => home.join(".ssh").join(pattern),
    };
    let (Some(dir), Some(file)) = (path.parent(), path.file_name().and_then(|f| f.to_str())) else {
        return Vec::new();
    };
    if !file.contains(['*', '?']) {
        return vec![path.clone()];
    }
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_str().is_some_and(|f| matches(file, f)))
        .map(|e| e.path())
        .collect();
    found.sort();
    found
}

/// A file name against a pattern with `*` and `?`, as ssh's glob does.
// practices-allow types: a file name and its pattern, as text
fn matches(pattern: &str, name: &str) -> bool {
    let (p, n): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
    let (mut pi, mut ni, mut star, mut from) = (0, 0, None, 0);
    while ni < n.len() {
        if p.get(pi).is_some_and(|c| *c == '?' || *c == n[ni]) {
            pi += 1;
            ni += 1;
        } else if p.get(pi) == Some(&'*') {
            star = Some(pi);
            from = ni;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            from += 1;
            ni = from;
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|c| *c == '*')
}

/// A host as `ssh -G` resolves it, unless it signs in as git.
fn resolve(program: &Path, name: &Host) -> Option<SshHost> {
    let mut ssh = Command::new(program);
    crate::sys::no_console(&mut ssh);
    let out = ssh
        .arg("-G")
        .arg(&name.0)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    let said = String::from_utf8_lossy(&out.stdout);
    let resolved = Resolved::read(&said);
    // practices-allow types: the account GitHub's and GitLab's ssh sign in as
    (resolved.user.0 != GIT).then(|| {
        let address = resolved.host_name.parse().ok();
        SshHost {
            name: Host(name.0.clone()),
            // ssh -G always names one: the login here when none is set.
            reaches: Reaches(format!("{}@{}", resolved.user.0, resolved.host_name)),
            here: address.is_some_and(on_a_network_here),
            address,
        }
    })
}

/// What `ssh -G` says of a host, as far as New tunnel shows it.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Resolved {
    pub(super) user: Account,
    pub(super) host_name: String,
    pub(super) port: Port,
}

impl Resolved {
    // practices-allow types: ssh -G's output, a line per option
    pub(super) fn read(said: &str) -> Self {
        let mut resolved = Self::default();
        for line in said.lines() {
            let Some((key, value)) = line.split_once(' ') else {
                continue;
            };
            let value = value.trim().to_owned();
            match key {
                // practices-allow types: ssh -G's own keyword
                "user" => resolved.user = Account(value),
                // practices-allow types: ssh -G's own keyword
                "hostname" => resolved.host_name = value,
                // practices-allow types: ssh -G's own keyword
                "port" => resolved.port = Port(value.parse().unwrap_or_default()),
                _ => {}
            }
        }
        resolved
    }
}

/// The address is on a network one of this computer's own addresses is
/// on (a virtual machine's host-only or shared network). Windows: not
/// told yet (docs/engineering/not-now.md), so every host is folded.
fn on_a_network_here(address: IpAddr) -> bool {
    #[cfg(unix)]
    {
        match address {
            IpAddr::V4(a) => crake_os::unix::interfaces().iter().any(|(_, own, mask)| {
                !own.is_loopback() && (u32::from(*own) & mask) == (u32::from(a) & mask)
            }),
            IpAddr::V6(a) => crake_os::unix::interfaces6()
                .iter()
                .any(|(_, own, prefix)| {
                    let mask = u128::MAX
                        .checked_shl(u32::from(V6_BITS - prefix))
                        .unwrap_or(0);
                    !own.is_loopback() && (u128::from(*own) & mask) == (u128::from(a) & mask)
                }),
        }
    }
    #[cfg(not(unix))]
    {
        let _ = address;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_lines_give_their_names_without_stars() {
        assert_eq!(
            Line::read("Host acme-box build-01"),
            Line::Host(vec![Host("acme-box".into()), Host("build-01".into())])
        );
        assert_eq!(
            Line::read("  host=nas \"*.acme.example\" !bad"),
            Line::Host(vec![Host("nas".into())])
        );
        assert_eq!(Line::read("Host *"), Line::Host(vec![]));
        assert_eq!(
            Line::read("Include ~/.orbstack/ssh/config conf.d/*"),
            Line::Include(vec![
                Pattern("~/.orbstack/ssh/config".into()),
                Pattern("conf.d/*".into())
            ])
        );
        assert_eq!(Line::read("  HostName 192.0.2.11"), Line::Other);
        assert_eq!(Line::read("# Host commented"), Line::Other);
    }

    #[test]
    fn include_patterns_match_as_ssh_s_glob_does() {
        assert!(matches("*", "config"));
        assert!(matches("*.conf", "vm.conf"));
        assert!(!matches("*.conf", "vm.conf.bak"));
        assert!(matches("vm?", "vm1"));
        assert!(!matches("vm?", "vm12"));
        assert!(matches("a*b*c", "axxbyyc"));
    }

    #[test]
    fn ssh_g_s_answer_gives_the_account_address_and_port() {
        let said = "user dev\nhostname 192.0.2.11\nport 2222\nforwardagent no\n";
        assert_eq!(
            Resolved::read(said),
            Resolved {
                user: Account("dev".into()),
                host_name: "192.0.2.11".into(),
                port: Port(2222),
            }
        );
    }

    #[cfg(unix)]
    #[test]
    fn an_address_on_no_network_here_isn_t_here() {
        // TEST-NET-3 is on no machine's own network.
        assert!(!on_a_network_here("203.0.113.40".parse().unwrap()));
        let own = crake_os::unix::interfaces()
            .into_iter()
            .find(|(_, a, _)| !a.is_loopback());
        if let Some((_, own, _)) = own {
            assert!(on_a_network_here(IpAddr::V4(own)));
        }
    }

    #[cfg(unix)]
    #[test]
    fn settings_and_what_they_include_are_read_with_ssh_g() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let ssh_dir = dir.path().join(".ssh");
        std::fs::create_dir_all(ssh_dir.join("conf.d")).unwrap();
        std::fs::write(
            ssh_dir.join("config"),
            "Host build-01\n  HostName 198.51.100.20\nInclude conf.d/*.conf\nHost github.com\nHost *\n  User dev\n",
        )
        .unwrap();
        std::fs::write(ssh_dir.join("conf.d/vm.conf"), "Host acme-box build-01\n").unwrap();
        let fake = dir.path().join("ssh");
        std::fs::write(
            &fake,
            "#!/bin/sh\ncase \"$2\" in\n\
             build-01) echo 'user ci'; echo 'hostname 198.51.100.20';;\n\
             acme-box) echo 'user dev'; echo 'hostname 127.0.0.1';;\n\
             github.com) echo 'user git'; echo 'hostname github.com';;\n\
             esac\n",
        )
        .unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let names = names_in(dir.path(), &ssh_dir.join("config"), 0);
        let host = |n: &str| Host(n.into());
        assert_eq!(
            names,
            [host("build-01"), host("acme-box"), host("github.com")]
        );
        let hosts: Vec<SshHost> = names.iter().filter_map(|n| resolve(&fake, n)).collect();
        assert_eq!(
            hosts
                .iter()
                .map(|h| h.reaches.0.as_str())
                .collect::<Vec<_>>(),
            ["ci@198.51.100.20", "dev@127.0.0.1"],
            "github.com signs in as git, so it isn't offered"
        );
    }
}
