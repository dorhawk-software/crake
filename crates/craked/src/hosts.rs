//! What Crake sends through each tunnel: pinned hosts and networks (kept until
//! unpinned) and learned hosts (expire after a while without traffic).
//! Saved to disk so decisions survive restarts; the kernel sets are a projection.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::added::{Added, Name, What};

/// Address lengths in bits: a single host's prefix.
pub const V4_BITS: u8 = Ipv4Addr::BITS as u8;
pub const V6_BITS: u8 = Ipv6Addr::BITS as u8;
/// The widest networks Crake will route; anything wider is most of the
/// internet.
const V4_WIDEST: u8 = 8;
const V6_WIDEST: u8 = 16;
/// Link-local unicast, fe80::/10, in an address's first 16 bits.
const LINK_LOCAL_V6: u16 = 0xfe80;
const LINK_LOCAL_V6_MASK: u16 = 0xffc0;

/// A host (a full-length prefix: `/32` for IPv4, `/128` for IPv6) or a
/// network, always stored with host bits cleared. Either address family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Target {
    addr: IpAddr,
    len: u8,
}

impl Target {
    pub fn host(addr: impl Into<IpAddr>) -> Self {
        let addr = addr.into();
        Self {
            len: full_len(addr),
            addr,
        }
    }

    pub fn addr(self) -> IpAddr {
        self.addr
    }

    pub fn prefix_len(self) -> u8 {
        self.len
    }

    pub fn is_host(self) -> bool {
        self.len == full_len(self.addr)
    }

    pub fn is_ipv6(self) -> bool {
        self.addr.is_ipv6()
    }

    fn mask(self) -> u128 {
        mask_bits(self.len, full_len(self.addr))
    }

    pub fn contains(self, ip: impl Into<IpAddr>) -> bool {
        let ip = ip.into();
        if ip.is_ipv6() != self.addr.is_ipv6() {
            return false;
        }
        host_bits(ip) & self.mask() == host_bits(self.addr)
    }

    /// `other` lies wholly inside this one (the same, or narrower).
    pub fn covers_target(self, other: Target) -> bool {
        self.len <= other.len && self.contains(other.addr)
    }

    /// This one less `other`, as the networks that are left (none when
    /// `other` covers it).
    pub fn without(self, other: Target) -> BTreeSet<Target> {
        if other.covers_target(self) {
            return BTreeSet::new();
        }
        if !self.covers_target(other) {
            return BTreeSet::from([self]);
        }
        let len = self.len + 1;
        let next = 1u128 << (full_len(self.addr) - len);
        let upper = match self.addr {
            IpAddr::V4(a) => Ipv4Addr::from(u32::from(a) | next as u32).into(),
            IpAddr::V6(a) => Ipv6Addr::from(u128::from(a) | next).into(),
        };
        let halves = [self.addr, upper].map(|addr| Self { addr, len });
        halves.into_iter().flat_map(|h| h.without(other)).collect()
    }

    /// Refuse what would break the machine or can't be meant: loopback,
    /// multicast, link-local, and anything far too wide (wider than a /8 for
    /// IPv4, /16 for IPv6).
    pub fn check_routable(self) -> Result<()> {
        let min = if self.addr.is_ipv6() {
            V6_WIDEST
        } else {
            V4_WIDEST
        };
        if self.len < min {
            bail!("{self} is too wide; the widest network Crake will route is a /{min}");
        }
        let bad = match self.addr {
            IpAddr::V4(a) => {
                a.is_unspecified()
                    || a.is_loopback()
                    || a.is_multicast()
                    || a.is_broadcast()
                    || a.is_link_local()
            }
            IpAddr::V6(a) => {
                a.is_unspecified()
                    || a.is_loopback()
                    || a.is_multicast()
                    // Link-local unicast fe80::/10.
                    || a.segments()[0] & LINK_LOCAL_V6_MASK == LINK_LOCAL_V6
            }
        };
        if bad {
            bail!("{self} can't go through a tunnel");
        }
        Ok(())
    }
}

/// How many bits a full-length prefix has for this address's family.
fn full_len(addr: IpAddr) -> u8 {
    if addr.is_ipv6() { V6_BITS } else { V4_BITS }
}

/// The address as its bits in the low end of a u128 (IPv4 in the low 32).
fn host_bits(addr: IpAddr) -> u128 {
    match addr {
        IpAddr::V4(a) => u128::from(u32::from(a)),
        IpAddr::V6(a) => u128::from(a),
    }
}

/// The top `len` bits set within a `full`-bit (32 or 128) address space.
fn mask_bits(len: u8, full: u8) -> u128 {
    if len == 0 {
        return 0;
    }
    let full = u32::from(full);
    let base = if full >= u32::from(V6_BITS) {
        u128::MAX
    } else {
        (1u128 << full) - 1
    };
    (base << (full - u32::from(len))) & base
}

impl FromStr for Target {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let s = s.trim();
        let (a_part, l_part) = match s.split_once('/') {
            Some((a, l)) => (a, Some(l)),
            None => (s, None),
        };
        let addr: IpAddr = a_part
            .parse()
            .with_context(|| format!("{s:?} is not an IP address or network"))?;
        let max = full_len(addr);
        let len = match l_part {
            Some(l) => l
                .parse::<u8>()
                .ok()
                .filter(|l| *l <= max)
                .with_context(|| format!("{s:?} has a bad prefix length"))?,
            None => max,
        };
        let t = Self { addr, len };
        let bits = host_bits(addr) & t.mask();
        let normalized = match addr {
            IpAddr::V4(_) => IpAddr::V4(Ipv4Addr::from(bits as u32)),
            IpAddr::V6(_) => IpAddr::V6(Ipv6Addr::from(bits)),
        };
        if normalized != addr {
            bail!(
                "{s} has host bits set; did you mean {}?",
                Self {
                    addr: normalized,
                    len
                }
            );
        }
        Ok(Self {
            addr: normalized,
            len,
        })
    }
}

impl TryFrom<String> for Target {
    type Error = anyhow::Error;
    fn try_from(s: String) -> Result<Self> {
        s.parse()
    }
}

impl From<Target> for String {
    fn from(t: Target) -> String {
        t.to_string()
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_host() {
            write!(f, "{}", self.addr)
        } else {
            write!(f, "{}/{}", self.addr, self.len)
        }
    }
}

/// How the connection that taught a tunnel a host went: `{"tcp": 5432}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LearnedOn {
    Tcp(u16),
    Udp(u16),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TunnelHosts {
    /// A retry can confirm the same visible edit without treating every
    /// duplicate pin or absent host as a successful request.
    #[serde(skip)]
    pub(crate) uncertain: BTreeMap<Target, RouteEdit>,
    #[serde(default)]
    pub pinned: BTreeSet<Target>,
    /// Host -> expiry, seconds since the epoch.
    #[serde(default)]
    pub learned: BTreeMap<IpAddr, u64>,
    /// Hosts you sent direct (undid): never learned again until you redo.
    #[serde(default)]
    pub direct: BTreeSet<IpAddr>,
    /// The name a learned host was learned under, when it came from DNS.
    #[serde(default)]
    pub names: BTreeMap<IpAddr, String>,
    /// When and how a learned host was learned: (seconds since the epoch,
    /// "probe" | "dns" | "inside" | "split" | "you").
    #[serde(default)]
    pub learned_how: BTreeMap<IpAddr, (u64, String)>,
    /// Last gateway address seen; nothing that covers it may be routed.
    #[serde(default)]
    pub gateway: Option<Ipv4Addr>,
    /// Domains it pushed when last connected: kept private while it's off.
    #[serde(default)]
    pub domains: Vec<String>,
    /// What it got when last connected: its DNS servers and its own
    /// network. Before it's switched on again, checked against the tunnels
    /// that are up (they can't share them).
    #[serde(default)]
    pub last_dns: Vec<Ipv4Addr>,
    #[serde(default)]
    pub last_net: Option<Target>,
    /// The last good answer its DNS gave for each name: (addresses, when),
    /// to keep known names working while that DNS doesn't answer.
    #[serde(default)]
    pub answers: BTreeMap<String, (Vec<IpAddr>, u64)>,
    /// What a host learned by probing was reached on (TCP or UDP and the
    /// port), so the hourly recheck tries it the same way. Hosts learned
    /// before it was kept (2026-10-28) have none: tried on 443, then 80.
    #[serde(default)]
    pub learned_on: BTreeMap<IpAddr, LearnedOn>,
    /// When its learned public hosts were last tried directly, seconds since
    /// the epoch (`Manager::recheck_public`: hourly while it's up; until
    /// 2026-10-28 once per version, in `rechecked`, now ignored).
    #[serde(default)]
    pub rechecked_at: Option<u64>,
    /// OpenVPN: data channel offload can't be used (the gateway made
    /// openvpn say "Use --disable-dco", or on Windows the profile made it
    /// turn offload off itself), so it starts without.
    #[serde(default)]
    pub no_dco: bool,
    /// Short names you chose this tunnel's full name for ("expert" ->
    /// ("expert.corp.acme.internal", when, seconds since the epoch)): kept
    /// until you forget them (`Manager::use_short_name`).
    #[serde(default)]
    pub short: BTreeMap<String, (String, u64)>,
    /// What you added by hand, newest last.
    #[serde(default)]
    pub added: Vec<Added>,
}

/// The rows an added name already had, by address.
pub struct Named {
    pub names: BTreeMap<IpAddr, Name>,
    pub pins: Vec<Target>,
}

/// Why a host was learned. Its word is what the hosts' file and tunnel
/// detail hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum How {
    Probe,
    Dns,
    Inside,
    Split,
    You,
}

impl How {
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Self::Probe => "probe",
            Self::Dns => "dns",
            Self::Inside => "inside",
            Self::Split => "split",
            Self::You => "you",
        }
    }
}

/// What "Forget all" takes out.
pub struct Taken {
    pub learned: BTreeSet<IpAddr>,
    pub direct: BTreeSet<IpAddr>,
}

impl TunnelHosts {
    /// Why it was learned is returned: a host already learned keeps its own.
    pub(crate) fn learn(
        &mut self,
        addr: IpAddr,
        description: &str,
        timeout: std::time::Duration,
    ) -> &mut String {
        let now = now();
        if self.learned.insert(addr, now + timeout.as_secs()).is_none() {
            self.learned_how.remove(&addr);
        }
        let (_, how) = self
            .learned_how
            .entry(addr)
            .or_insert_with(|| (now, description.to_owned()));
        how
    }

    pub(crate) fn follow(&mut self, host: &Name, addr: IpAddr, timeout: std::time::Duration) {
        "you".clone_into(self.learn(addr, "you", timeout));
        self.names.insert(addr, host.as_str().to_owned());
        for a in &mut self.added {
            if a.what.fit(host).is_some() {
                a.addrs.insert(addr);
            }
        }
    }

    /// Drop learned hosts whose time is up.
    pub fn expire(&mut self, now: u64) {
        self.learned.retain(|_, exp| *exp > now);
        let (learned, pinned, direct) = (&self.learned, &self.pinned, &self.direct);
        self.names.retain(|a, _| {
            learned.contains_key(a) || pinned.contains(&Target::host(*a)) || direct.contains(a)
        });
        self.learned_how
            .retain(|a, _| learned.contains_key(a) || pinned.contains(&Target::host(*a)));
        self.learned_on.retain(|a, _| learned.contains_key(a));
        for added in &mut self.added {
            added.addrs.retain(|a| learned.contains_key(a));
        }
    }

    /// Already sent through the tunnel, learned or pinned (directly or by network).
    pub fn covers(&self, addr: impl Into<IpAddr>) -> bool {
        let addr = addr.into();
        self.learned.contains_key(&addr) || self.pinned.iter().any(|p| p.contains(addr))
    }

    /// The addresses that go through for what you added, networks aside.
    pub fn added_addrs(&self) -> BTreeSet<IpAddr> {
        let targets = self.added.iter().filter_map(|a| match &a.what {
            What::Target(t) if t.is_host() => Some(t.addr()),
            _ => None,
        });
        let names = self.added.iter().flat_map(|a| a.addrs.iter().copied());
        names.chain(targets).collect()
    }

    /// The rows `what`'s names already have, which become part of it:
    /// pinned ones are unpinned, ones sent direct aren't any more.
    pub fn take_named(&mut self, what: &What) -> Named {
        let names: BTreeMap<IpAddr, Name> = self
            .names
            .iter()
            .filter_map(|(a, n)| Some((*a, Name::new(n)?)))
            .filter(|(_, n)| what.fit(n).is_some())
            .collect();
        let mut pins = Vec::new();
        for addr in names.keys() {
            self.direct.remove(addr);
            let pin = Target::host(*addr);
            let added = self.added.iter().any(|a| a.what == What::Target(pin));
            if !added && self.pinned.remove(&pin) {
                pins.push(pin);
            }
        }
        Named { names, pins }
    }

    /// What went through for something you added, taken out; what another
    /// thing you added wants stays.
    pub fn drop_added(&mut self, gone: &Added) -> BTreeSet<IpAddr> {
        let mut addrs = gone.addrs.clone();
        if let What::Target(target) = &gone.what {
            self.pinned.remove(target);
            if target.is_host() {
                addrs.insert(target.addr());
            }
        }
        let wanted = self.added_addrs();
        addrs.retain(|a| !wanted.contains(a));
        for a in &addrs {
            self.unlearn(*a);
        }
        addrs
    }

    fn unlearn(&mut self, addr: IpAddr) {
        self.learned.remove(&addr);
        self.learned_how.remove(&addr);
        self.learned_on.remove(&addr);
        if !self.pinned.contains(&Target::host(addr)) {
            self.names.remove(&addr);
        }
    }

    /// The learned hosts on the never list, taken out. What you pinned or
    /// added stays, unused while it's on the list (`Never::keeps`).
    pub fn take_never(&mut self, never: &crate::settings::Never) -> BTreeMap<IpAddr, String> {
        let name = |a: &IpAddr| self.names.get(a);
        let listed = |a: &&IpAddr| never.covers(name(a).map(String::as_str), **a);
        let shown = |a: &IpAddr| (*a, name(a).cloned().unwrap_or_else(|| a.to_string()));
        let gone: BTreeMap<_, _> = self.learned.keys().filter(listed).map(shown).collect();
        for addr in gone.keys() {
            self.unlearn(*addr);
        }
        for added in &mut self.added {
            added.addrs.retain(|a| !gone.contains_key(a));
        }
        gone
    }

    /// What was learned and what was sent direct, taken out; what you
    /// pinned or added stays.
    pub fn take_learned(&mut self) -> Taken {
        let yours = self.added_addrs();
        let kept = |a: &IpAddr| {
            yours.contains(a) || self.pinned.iter().any(|p| p.is_host() && p.addr() == *a)
        };
        let (stay, learned) = std::mem::take(&mut self.learned)
            .into_iter()
            .partition::<BTreeMap<_, _>, _>(|(a, _)| yours.contains(a));
        let taken = Taken {
            learned: learned.into_keys().collect(),
            direct: std::mem::take(&mut self.direct),
        };
        for a in taken.learned.union(&taken.direct).filter(|a| !kept(a)) {
            self.names.remove(a);
            self.learned_how.remove(a);
        }
        self.learned = stay;
        taken
    }

    /// How many things go through the tunnel: each pinned, learned or
    /// added one, an added name's addresses as one.
    pub fn count(&self) -> usize {
        let yours = self.added_addrs();
        let learned = self.learned.keys().filter(|a| !yours.contains(a)).count();
        let pins = self
            .pinned
            .iter()
            .filter(|p| !self.added.iter().any(|a| a.what == What::Target(**p)));
        learned + pins.count() + self.added.len()
    }

    /// Seconds left for each learned host.
    pub fn learned_remaining(&self, now: u64) -> Vec<(IpAddr, u64)> {
        self.learned
            .iter()
            .filter(|(_, e)| **e > now)
            .map(|(a, e)| (*a, e - now))
            .collect()
    }

    /// Remember what its DNS said for `name`. True when that's news.
    pub fn remember(&mut self, name: &str, addrs: &[IpAddr], now: u64) -> bool {
        const KEEP: usize = 1000;
        // An A answer and an AAAA answer come apart: each replaces only the
        // addresses of its own family.
        let mut all: Vec<IpAddr> = self
            .answers
            .get(name)
            .map(|(a, _)| {
                a.iter()
                    .copied()
                    .filter(|old| !addrs.iter().any(|new| new.is_ipv6() == old.is_ipv6()))
                    .collect()
            })
            .unwrap_or_default();
        all.extend_from_slice(addrs);
        let fresh = self.answers.get(name).is_none_or(|(a, at)| {
            *a != all || now.saturating_sub(*at) > crate::units::SECS_PER_HOUR
        });
        if fresh {
            self.answers.insert(name.to_owned(), (all, now));
            if self.answers.len() > KEEP {
                // The longest unseen goes.
                if let Some(old) = self
                    .answers
                    .iter()
                    .min_by_key(|(_, (_, at))| *at)
                    .map(|(n, _)| n.clone())
                {
                    self.answers.remove(&old);
                }
            }
        }
        fresh
    }

    pub fn is_empty(&self) -> bool {
        self.pinned.is_empty() && self.learned.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RouteEdit {
    Pin { learned: bool },
    Forget(Forgot),
}

/// Which of a target's routes were there to forget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Forgot {
    pub pinned: bool,
    pub learned: bool,
}

impl From<Forgot> for RouteEdit {
    fn from(forgot: Forgot) -> Self {
        Self::Forget(forgot)
    }
}

/// A failed rename returns no value. After rename, project the visible
/// change before reporting a possible failure to sync the directory.
pub(crate) struct Published<T> {
    pub value: T,
    pub durability: Result<()>,
}

#[derive(Debug, Clone)]
pub struct HostStore {
    path: PathBuf,
    pub tunnels: BTreeMap<String, TunnelHosts>,
}

impl HostStore {
    /// A missing file is an empty store. A damaged one is set aside, not lost.
    pub fn load(path: &Path) -> Self {
        let tunnels = match std::fs::read_to_string(path) {
            Ok(text) => match serde_json::from_str(&text) {
                Ok(t) => t,
                Err(e) => {
                    let aside = path.with_extension("damaged");
                    tracing::error!(
                        "{} is damaged ({e}); moved to {}",
                        path.display(),
                        aside.display()
                    );
                    let _ = std::fs::rename(path, &aside);
                    BTreeMap::new()
                }
            },
            Err(_) => BTreeMap::new(),
        };
        Self {
            path: path.to_owned(),
            tunnels,
        }
    }

    pub fn tunnel(&mut self, name: &str) -> &mut TunnelHosts {
        self.tunnels.entry(name.to_owned()).or_default()
    }

    /// Publish the edited store only after a successful save. The caller
    /// holds the store lock until the edit and rename have both finished.
    pub(crate) fn edit<T>(&mut self, change: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        self.edit_with_sync(change, |dir| std::fs::File::open(dir)?.sync_all())
    }

    fn edit_with_sync<T>(
        &mut self,
        change: impl FnOnce(&mut Self) -> Result<T>,
        sync_directory: impl FnOnce(&Path) -> std::io::Result<()>,
    ) -> Result<T> {
        let published = self.publish_with_sync(change, sync_directory)?;
        published.durability?;
        Ok(published.value)
    }

    pub(crate) fn publish<T>(
        &mut self,
        change: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<Published<T>> {
        self.publish_with_sync(change, |dir| std::fs::File::open(dir)?.sync_all())
    }

    pub(crate) fn route_edit<T: Into<RouteEdit> + Copy>(
        &mut self,
        name: &str,
        target: Target,
        change: impl FnOnce(&mut TunnelHosts, Option<RouteEdit>) -> Result<T>,
    ) -> Result<Published<T>> {
        let published = self.publish(|next| {
            let hosts = next.tunnel(name);
            let retry = hosts.uncertain.remove(&target);
            change(hosts, retry)
        })?;
        if published.durability.is_err() {
            self.tunnel(name)
                .uncertain
                .insert(target, published.value.into());
        }
        Ok(published)
    }

    fn publish_with_sync<T>(
        &mut self,
        change: impl FnOnce(&mut Self) -> Result<T>,
        sync_directory: impl FnOnce(&Path) -> std::io::Result<()>,
    ) -> Result<Published<T>> {
        let mut next = self.clone();
        let result = change(&mut next)?;
        next.write().context(crake_proto::save_failed())?;
        *self = next;
        // The rename is visible even if the directory sync fails. Keep
        // memory consistent with that file and report uncertain durability.
        let durability = if cfg!(unix)
            && let Some(dir) = self.path.parent()
        {
            sync_directory(dir).context(crake_proto::save_uncertain())
        } else {
            Ok(())
        };
        Ok(Published {
            value: result,
            durability,
        })
    }

    fn write(&self) -> Result<()> {
        use std::io::Write;
        let path = &self.path;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("tmp");
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(&serde_json::to_vec_pretty(&self.tunnels)?)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(tmp, path)?;
        Ok(())
    }

    /// Background saves without a requesting client.
    pub fn save(&self) {
        if let Err(e) = self.write() {
            tracing::error!("saving {}: {e:#}", self.path.display());
        }
    }
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets() {
        let h: Target = "10.33.1.1".parse().unwrap();
        assert!(h.is_host());
        assert_eq!(h.to_string(), "10.33.1.1");
        let v4 = |s: &str| s.parse::<IpAddr>().unwrap();
        let n: Target = "10.40.0.0/16".parse().unwrap();
        assert!(n.contains(v4("10.40.9.9")));
        assert!(!n.contains(v4("10.41.0.1")));
        assert!("10.40.0.1/16".parse::<Target>().is_err());
        assert!("10.40.0.0/33".parse::<Target>().is_err());
        assert!("intranet".parse::<Target>().is_err());
        let bad = |s: &str| s.parse::<Target>().unwrap().check_routable().is_err();
        let ok = |s: &str| s.parse::<Target>().unwrap().check_routable().is_ok();
        assert!(bad("0.0.0.0/0"));
        assert!(bad("10.0.0.0/7"));
        assert!(bad("127.0.0.1"));
        assert!(bad("169.254.1.1"));
        assert!(ok("10.0.0.0/8"));
    }

    #[test]
    fn ipv6_targets() {
        let v6 = |s: &str| s.parse::<IpAddr>().unwrap();
        let h: Target = "fd00:dead:beef::1".parse().unwrap();
        assert!(h.is_host());
        assert!(h.is_ipv6());
        assert_eq!(h.prefix_len(), 128);
        assert_eq!(h.to_string(), "fd00:dead:beef::1");

        let n: Target = "fd00:dead:beef::/48".parse().unwrap();
        assert!(!n.is_host());
        assert!(n.contains(v6("fd00:dead:beef:1234::9")));
        assert!(!n.contains(v6("fd00:dead:beff::1")));
        // Families don't mix: a v6 network never contains a v4 address.
        assert!(!n.contains("10.0.0.1".parse::<IpAddr>().unwrap()));
        assert_eq!(n.to_string(), "fd00:dead:beef::/48");

        assert!("fd00::1/48".parse::<Target>().is_err()); // host bits set
        assert!("fd00::/129".parse::<Target>().is_err()); // bad prefix
        let bad = |s: &str| s.parse::<Target>().unwrap().check_routable().is_err();
        let ok = |s: &str| s.parse::<Target>().unwrap().check_routable().is_ok();
        assert!(bad("::/0")); // too wide
        assert!(bad("fd00::/8")); // wider than /16
        assert!(bad("::1")); // loopback
        assert!(bad("fe80::1")); // link-local
        assert!(bad("ff02::1")); // multicast
        assert!(ok("fd00:dead:beef::/48"));
        assert!(ok("2001:db8::1")); // documentation host
    }

    #[test]
    #[cfg(unix)]
    fn failed_directory_sync_reports_uncertainty_and_keeps_the_visible_owner() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hosts.json");
        let mut store = HostStore::load(&path);
        store.save();
        let target: Target = "192.0.2.3".parse().unwrap();
        let err = store
            .edit_with_sync(
                |next| {
                    next.tunnel("acme").pinned.insert(target);
                    Ok(())
                },
                |parent| {
                    assert_eq!(parent, dir.path());
                    assert!(
                        HostStore::load(&path)
                            .tunnel("acme")
                            .pinned
                            .contains(&target)
                    );
                    Err(std::io::Error::other("directory sync failed"))
                },
            )
            .unwrap_err();
        assert_eq!(err.to_string(), crake_proto::save_uncertain());
        assert!(store.tunnel("acme").pinned.contains(&target));
        assert_eq!(
            serde_json::to_string(&store.tunnels).unwrap(),
            serde_json::to_string(&HostStore::load(&path).tunnels).unwrap()
        );
    }

    #[test]
    fn store_round_trip_and_expiry() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hosts.json");
        let mut s = HostStore::load(&path);
        let t = s.tunnel("acme");
        t.pinned.insert("10.40.0.0/16".parse().unwrap());
        t.learned.insert("10.33.1.1".parse().unwrap(), 1000);
        t.learned.insert("10.33.1.2".parse().unwrap(), 10);
        s.save();

        let mut s = HostStore::load(&path);
        let t = s.tunnel("acme");
        assert_eq!(t.pinned.len(), 1);
        assert_eq!(
            t.learned_remaining(100),
            vec![("10.33.1.1".parse().unwrap(), 900)]
        );
        t.expire(100);
        assert_eq!(t.learned.len(), 1);
    }

    #[test]
    fn damaged_store_is_set_aside() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hosts.json");
        std::fs::write(&path, "{not json").unwrap();
        let s = HostStore::load(&path);
        assert!(s.tunnels.is_empty());
        assert!(dir.path().join("hosts.damaged").exists());
    }
}
