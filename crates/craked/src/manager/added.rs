//! What you add to a tunnel by hand (`added::What`): a name's addresses go
//! through the tunnel whatever they are, now or later, as do those of every
//! name a pattern fits (`**.one`, `*ppt*.one`); an address or a network is
//! pinned. Until 2026-12-01
//! adding a name sent the IPv4 addresses it had at that moment: a public
//! service whose name gives another address each minute had to be added
//! again and again, and apps went around the tunnel over IPv6.

use std::time::SystemTime;

use super::*;
use crate::added::{Added, Fit, Name, What};
use crate::policy::Learning;

/// How long the system's DNS gets for a name a tunnel's DNS doesn't have.
const LOOKUP_WAIT: Duration = Duration::from_secs(3);

/// What becomes of a public answer.
pub(super) enum Follow {
    /// Not about a name you added.
    NotAdded,
    /// Let through: what it needs is routed.
    Let,
    /// This instead.
    // practices-allow types: a DNS message to send
    Instead(Vec<u8>),
}

/// A name you added, and how to find it on its tunnel.
pub(super) struct Way {
    name: String,
    device_name: String,
    servers: Vec<Ipv4Addr>,
    ipv6: bool,
}

impl Manager {
    /// Tunnel detail's "Add": a name, a pattern, an address or a network.
    ///
    /// A name's addresses are looked up next (`find_added`): the answer
    /// doesn't wait for DNS.
    pub async fn add(&self, name: &str, what: &What) -> Result<String> {
        let label = self.may_add(name, what)?;
        match what {
            What::Target(target) => self.add_target(name, *target).await?,
            What::Name(_) | What::Like(_) => self.add_names(name, what).await?,
        }
        let msg = match what {
            What::Target(_) => format!("Sent {what} through {label}."),
            _ => format!("Added {what} to {label}."),
        };
        self.record_hosts(
            LogKind::Routed,
            name,
            &msg,
            "You added it. It stays until you forget it.".into(),
            vec![what.to_string()],
        );
        Ok(msg)
    }

    /// The tunnel's label, or why it can't be added to it.
    fn may_add(&self, name: &str, what: &What) -> Result<String> {
        let label = self.entry(name)?.label;
        self.check_added(name, what)?;
        if self.settings.lock().unwrap().never().covers_added(what) {
            bail!(
                "{what} is on your list of what never goes through a tunnel (Settings, Learning)."
            );
        }
        let store = self.hosts.lock().unwrap();
        let has = |t: &TunnelHosts| t.added.iter().any(|a| a.what == *what);
        if store.tunnels.get(name).is_some_and(has) {
            bail!("{what} already goes through {label}.");
        }
        let other = store
            .tunnels
            .iter()
            .find(|(_, t)| has(t))
            .map(|(n, _)| n.clone());
        drop(store);
        // A removed tunnel's hosts are gone with it: `entry` knows the rest.
        if let Some(Found { label: other, .. }) = other.and_then(|n| self.entry(&n).ok()) {
            bail!("{what} already goes through {other}. Forget it there first.");
        }
        Ok(label)
    }

    /// An address or a network: pinned, and an address learned too, which
    /// is how Crake knows when it was last used.
    async fn add_target(&self, name: &str, target: Target) -> Result<()> {
        let _ops = self.ops.lock().await;
        let Guarded {
            label,
            gateways: gw,
        } = self.prepare(name)?;
        guard(&label, target, &gw)?;
        if target.is_host()
            && let Some(owner) = self.owner_of(target.addr(), name)
        {
            let owner = self.label(&owner);
            bail!(
                "{target} already goes through {owner}. One address goes through one tunnel at a time: forget it there first."
            );
        }
        let published = self.hosts.lock().unwrap().publish(|store| {
            let th = store.tunnel(name);
            th.uncertain.remove(&target);
            th.pinned.insert(target);
            th.direct.retain(|a| !target.contains(*a));
            th.added.push(added(What::Target(target)));
            if target.is_host() {
                th.learn(
                    target.addr(),
                    "you",
                    Duration::from_secs(self.timeout_for(name)),
                );
            }
            Ok(())
        })?;
        if self.is_routed(name) {
            self.routing
                .add_pinned(name, target, &self.pins(name))
                .await?;
            if target.is_host() {
                self.routing
                    .add_learned(name, target.addr(), self.timeout_for(name))
                    .await?;
            }
        }
        published.durability
    }

    /// A name or every name under one: followed from now on. What its names
    /// are known to be already goes through at once.
    async fn add_names(&self, name: &str, what: &What) -> Result<()> {
        let ops = self.ops.lock().await;
        let hosts::Published {
            value: known,
            durability,
        } = self.stage_names(name, what)?;
        for addr in known.names.keys() {
            if self.is_routed(name) {
                self.routing
                    .add_learned(name, *addr, self.timeout_for(name))
                    .await?;
            }
        }
        for pin in known.pins {
            if self.is_routed(name) {
                let pins = self.pins(name);
                self.routing.remove_pinned(name, pin, &pins).await?;
            }
        }
        drop(ops);
        self.update_listed().await;
        // Asked again rather than taken from the system's cache, and over
        // new connections.
        self.resolved.flush().await;
        for addr in self.seen_of(what) {
            crate::conntrack::close_to(Target::host(addr)).await;
        }
        durability
    }

    fn stage_names(&self, name: &str, what: &What) -> Result<hosts::Published<hosts::Named>> {
        let Guarded { label, gateways } = self.prepare(name)?;
        let may = self.by_hand(name);
        // Check scope and existing owners before changing any pins or
        // direct exceptions. owner_of also locks the store.
        let mut current = self
            .hosts
            .lock()
            .unwrap()
            .tunnels
            .get(name)
            .cloned()
            .unwrap_or_default();
        for (addr, host) in current.take_named(what).names {
            guard(&label, Target::host(addr), &gateways)?;
            if !may.allows(Some(host.as_str()), addr)
                || self.never(Some(host.as_str()), addr)
                || self.owner_of(addr, name).is_some()
            {
                bail!("Crake couldn’t add {what} to {label}. Check the route for {addr}.");
            }
        }
        self.hosts.lock().unwrap().publish(|store| {
            let th = store.tunnel(name);
            let known = th.take_named(what);
            th.added.push(added(what.clone()));
            for (addr, host) in &known.names {
                th.follow(host, *addr, Duration::from_secs(self.timeout_for(name)));
            }
            Ok(known)
        })
    }

    /// The addresses of a name just added.
    pub async fn find_added(&self, name: &str, what: &What) {
        if let What::Name(host) = what {
            let addrs = self.look_up(name, host).await;
            self.follow_addrs(name, host, &addrs).await;
        }
    }

    /// The addresses names of `what` were answered with lately.
    fn seen_of(&self, what: &What) -> Vec<IpAddr> {
        self.seen_names
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, (n, _))| Name::new(n).is_some_and(|n| what.fit(&n).is_some()))
            .map(|(a, _)| *a)
            .collect()
    }

    /// What the tunnel's DNS says `name` is, else the system's. Nothing for
    /// a tunnel that isn't up: its name is followed once it is.
    async fn look_up(&self, name: &str, host: &Name) -> Vec<IpAddr> {
        let Some(way) = self.open_way(name) else {
            return Vec::new();
        };
        let mut addrs = Vec::new();
        for qtype in [RecordType::A, RecordType::AAAA] {
            if let Some(reply) = ask(&way.device_name, &way.servers, host.as_str(), qtype).await {
                addrs.extend(dns::records(&reply));
            }
        }
        if addrs.is_empty() && self.routing.is_real() {
            let system = tokio::net::lookup_host((host.as_str(), 0));
            if let Ok(Ok(found)) = tokio::time::timeout(LOOKUP_WAIT, system).await {
                addrs.extend(found.map(|a| a.ip()));
            }
        }
        addrs.retain(|a| way.ipv6 || a.is_ipv4());
        addrs
    }

    /// How to reach a tunnel that's up; a DNS that stopped answering isn't
    /// asked.
    fn open_way(&self, name: &str) -> Option<Way> {
        let down = self.dns_down.lock().unwrap().contains_key(name);
        let map = self.tunnels.lock().unwrap();
        let entry = map.get(name).filter(|e| e.routed)?;
        let info = entry.info.as_ref()?;
        Some(Way {
            name: name.to_owned(),
            device_name: info.device.clone(),
            servers: if down { Vec::new() } else { info.dns.clone() },
            ipv6: info.address6.is_some(),
        })
    }

    /// The tunnel `name` was added to, the closest fit of all, while that
    /// tunnel is up.
    pub(super) fn following(&self, name: &Name) -> Option<Way> {
        let (_, tunnel) = {
            let store = self.hosts.lock().unwrap();
            let fits = store.tunnels.iter().flat_map(|(tunnel, t)| {
                t.added
                    .iter()
                    .filter_map(|a| a.what.fit(name))
                    .map(move |fit: Fit| (fit, tunnel.clone()))
            });
            fits.max_by_key(|(fit, _)| *fit)?
        };
        if self
            .settings
            .lock()
            .unwrap()
            .never()
            .covers_added(&What::Name(name.clone()))
        {
            return None;
        }
        self.open_way(&tunnel)
    }

    /// A public answer about a name you added: its addresses go through the
    /// tunnel, as its DNS knows them, else as public DNS does. Records that
    /// would take the app around the tunnel (addresses of a family it
    /// doesn't have; HTTPS records, which carry addresses too) are held
    /// back.
    // practices-allow types: a DNS message as it came
    pub(super) async fn follow_answer(&self, payload: &[u8]) -> Follow {
        let Some(asked) = dns::Where::parse(payload) else {
            return Follow::NotAdded;
        };
        let question = &asked.question;
        let Some((name, way)) =
            Name::new(&question.name).and_then(|n| self.following(&n).map(|way| (n, way)))
        else {
            return Follow::NotAdded;
        };
        let other_family = question.qtype == RecordType::AAAA && !way.ipv6;
        if other_family || !matches!(question.qtype, RecordType::A | RecordType::AAAA) {
            return asked.without_records().map_or(Follow::Let, Follow::Instead);
        }
        let reply = ask(
            &way.device_name,
            &way.servers,
            name.as_str(),
            question.qtype,
        )
        .await;
        if let Some(reply) = reply {
            let addrs = dns::records(&reply);
            if !addrs.is_empty() {
                if !self.follow_addrs(&way.name, &name, &addrs).await {
                    return Follow::Instead(question.servfail().expect("valid DNS question"));
                }
                return dns::rewrite(question, reply).map_or(Follow::Let, Follow::Instead);
            }
        }
        if let Some(answer) = dns::parse_message(payload) {
            self.remember_names(&answer);
            if !self.follow_addrs(&way.name, &name, &answer.addrs).await {
                return Follow::Instead(question.servfail().expect("valid DNS question"));
            }
        }
        Follow::Let
    }

    /// A tunnel's DNS answered with a name you added: to this tunnel or
    /// another. None for other names; false if following failed.
    pub(super) async fn follow_from_dns(&self, answer: &Answer) -> Option<bool> {
        let name = Name::new(&answer.name)?;
        let way = self.following(&name)?;
        Some(self.follow_addrs(&way.name, &name, &answer.addrs).await)
    }

    /// The addresses of a name you added, through its tunnel.
    async fn follow_addrs(&self, name: &str, host: &Name, addrs: &[IpAddr]) -> bool {
        let _ops = self.ops.lock().await;
        let Ok(Guarded {
            label,
            gateways: gw,
        }) = self.prepare(name)
        else {
            return false;
        };
        let may = self.by_hand(name);
        let mut confirmed = true;
        for addr in addrs {
            let target = Target::host(*addr);
            let left = self.is_direct(name, *addr)
                || !may.allows(Some(host.as_str()), *addr)
                || self.never(Some(host.as_str()), *addr)
                || guard(&label, target, &gw).is_err();
            if left {
                continue;
            }
            if let Some(owner) = self.owner_of(*addr, name) {
                self.contested(name, &label, &owner, host.as_str(), *addr);
                continue;
            }
            if let Err(e) = self.follow_one(name, host, *addr).await {
                confirmed = false;
                tracing::error!("following {host} ({addr}) for {name}: {e:#}");
                self.log.system(
                    Some(name),
                    format!("Crake couldn’t confirm the route for {host}."),
                    Some(e.to_string()),
                );
            }
        }
        confirmed
    }

    pub(super) async fn follow_one(&self, name: &str, host: &Name, addr: IpAddr) -> Result<()> {
        let published = self.hosts.lock().unwrap().publish(|store| {
            let th = store.tunnel(name);
            if !th.added.iter().any(|a| a.what.fit(host).is_some()) {
                bail!("{host} is no longer on this tunnel.");
            }
            th.follow(host, addr, Duration::from_secs(self.timeout_for(name)));
            Ok(())
        })?;
        if self.is_routed(name) {
            self.routing
                .add_learned(name, addr, self.timeout_for(name))
                .await?;
        }
        published.durability
    }

    fn is_direct(&self, name: &str, addr: IpAddr) -> bool {
        self.hosts
            .lock()
            .unwrap()
            .tunnels
            .get(name)
            .is_some_and(|t| t.direct.contains(&addr))
    }

    /// Forget something you added; None if you didn't add it.
    pub(super) async fn forget_added(&self, name: &str, what: &What) -> Option<Result<String>> {
        let _ops = self.ops.lock().await;
        if !self
            .hosts
            .lock()
            .unwrap()
            .tunnels
            .get(name)?
            .added
            .iter()
            .any(|a| a.what == *what)
        {
            return None;
        }
        Some(self.drop_added(name, what).await)
    }

    async fn drop_added(&self, name: &str, what: &What) -> Result<String> {
        let label = self.prepare(name)?.label;
        let hosts::Published {
            value: (gone, addrs),
            durability,
        } = self.hosts.lock().unwrap().publish(|store| {
            let th = store.tunnel(name);
            let i = th
                .added
                .iter()
                .position(|a| a.what == *what)
                .context("The entry has changed.")?;
            let gone = th.added.remove(i);
            let addrs = th.drop_added(&gone);
            Ok((gone, addrs))
        })?;
        let pin = match &gone.what {
            What::Target(target) => Some(*target),
            What::Name(_) | What::Like(_) => None,
        };
        self.remember_removal(name, pin, &addrs, durability.is_err());
        if let Some(target) = pin.filter(|_| self.is_routed(name)) {
            self.routing
                .remove_pinned(name, target, &self.pins(name))
                .await?;
        }
        if self.is_routed(name) {
            for a in &addrs {
                self.routing.remove_learned(name, *a).await?;
            }
        }
        self.probed
            .lock()
            .unwrap()
            .retain(|a, _| !addrs.contains(a));
        self.update_listed().await;
        self.resolved.flush().await;
        for a in &addrs {
            crate::conntrack::close_to(Target::host(*a)).await;
        }
        if let Some(network) = pin.filter(|t| !t.is_host()) {
            crate::conntrack::close_to(network).await;
        }
        durability?;
        let what = gone.what;
        let msg = format!("Stopped sending {what} through {label}.");
        // An address or a network has no Redo, as when it's unpinned.
        let redo = match &what {
            What::Name(_) | What::Like(_) => vec![what.to_string()],
            What::Target(_) => Vec::new(),
        };
        let reason = "You forgot it. Next time it's needed, Crake finds out again.".into();
        self.record_hosts(LogKind::Undone, name, &msg, reason, redo);
        Ok(msg)
    }

    fn remember_removal(
        &self,
        name: &str,
        pin: Option<Target>,
        addrs: &std::collections::BTreeSet<IpAddr>,
        uncertain: bool,
    ) {
        let Some(target) = pin.filter(|_| uncertain) else {
            return;
        };
        self.hosts.lock().unwrap().tunnel(name).uncertain.insert(
            target,
            hosts::RouteEdit::Forget(hosts::Forgot {
                pinned: true,
                learned: addrs.contains(&target.addr()),
            }),
        );
    }

    fn by_hand(&self, name: &str) -> Learning {
        self.tunnels
            .lock()
            .unwrap()
            .get(name)
            .map(|e| e.config.by_hand())
            .unwrap_or_default()
    }

    /// What the tunnel's policy says to `what` it doesn't allow.
    fn check_added(&self, name: &str, what: &What) -> Result<()> {
        let may = self.by_hand(name);
        if may.allows_added(what) {
            return Ok(());
        }
        let map = self.tunnels.lock().unwrap();
        let config = &map.get(name).context("no such tunnel")?.config;
        let label = config.display();
        match &config.managed {
            Some(it) if may != Learning::FullTunnel => {
                let org = &it.organisation;
                bail!("{org} only allows {} through {label}.", may.scope())
            }
            _ => bail!("Everything already goes through {label} (full tunnel)."),
        }
    }

    /// What you added to a tunnel, newest first.
    pub fn added(&self, name: &str) -> Vec<AddedRow> {
        let store = self.hosts.lock().unwrap();
        let Some(t) = store.tunnels.get(name) else {
            return Vec::new();
        };
        let now = hosts::now();
        let timeout = self.timeout_for(name);
        let forgets = self.forget_after(name).is_some();
        let used_ago = |a: &IpAddr| {
            let left = t.learned.get(a)?.saturating_sub(now);
            forgets.then(|| Duration::from_secs(timeout.saturating_sub(left)))
        };
        t.added
            .iter()
            .rev()
            .map(|a| AddedRow {
                what: a.what.clone(),
                at: a.at,
                addresses: match &a.what {
                    What::Target(_) => None,
                    What::Name(_) | What::Like(_) => Some(a.addrs.len()),
                },
                used_ago: match &a.what {
                    What::Target(target) => used_ago(&target.addr()),
                    What::Name(_) | What::Like(_) => a.addrs.iter().filter_map(used_ago).min(),
                },
            })
            .collect()
    }
}

/// One thing you added, as tunnel detail lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedRow {
    pub what: What,
    pub at: SystemTime,
    /// How many addresses its names have now.
    pub addresses: Option<usize>,
    /// How long since one of them last carried traffic.
    pub used_ago: Option<Duration>,
}

fn added(what: What) -> Added {
    Added {
        what,
        at: SystemTime::now(),
        addrs: std::collections::BTreeSet::new(),
    }
}
