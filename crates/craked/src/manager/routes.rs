//! A tunnel's routing and DNS registration put in place and taken away, and
//! learned hosts' expiry read back from the kernel.

use super::timed::{Step, timed};
use super::*;

/// Why encrypted public DNS matters to Crake.
const ENCRYPTED_DNS: &str = "Crake can't see when public DNS doesn't know a name, so it can't ask \
     your tunnels about it: a name only a tunnel's DNS knows, outside that tunnel's domains, won't \
     be found. Names under the tunnels' domains work as usual.";

impl Manager {
    /// Load the tunnel's pinned and learned hosts into the kernel. Returns how
    /// many destinations now go through it.
    pub(super) async fn apply_routing(
        &self,
        name: &str,
        label: &str,
        info: &TunnelInfo,
    ) -> Result<usize> {
        let _ops = self.ops.lock().await;
        let index = self.entry(name)?.index;
        if self.is_routed(name) {
            self.refresh_on_connect(name).await;
        }
        let now = hosts::now();
        let never = self.settings.lock().unwrap().never();
        let (pinned, learned, skipped) = {
            let mut store = self.hosts.lock().unwrap();
            let t = store.tunnel(name);
            t.gateway = info.gateway.or(t.gateway);
            t.expire(now);
            let gws = info.gateways().or_saved(t.gateway);
            let ok = |x: Target| guard(label, x, &gws).is_ok();
            t.take_never(&never);
            let pinned: Vec<Target> = t.pinned.iter().copied().filter(|x| ok(*x)).collect();
            let learned: Vec<(IpAddr, u64)> = t
                .learned_remaining(now)
                .into_iter()
                .filter(|(a, _)| ok(Target::host(*a)))
                .collect();
            let skipped = t.pinned.len() + t.learned.len() - pinned.len() - learned.len();
            // This refresh mirrors existing intent. A failed cache write is
            // logged, but must not prevent installing the saved routes.
            let pinned = never_list::without(&never, &pinned, &t.names);
            store.save();
            (pinned, learned, skipped)
        };
        if skipped > 0 {
            self.log.system(
                Some(name),
                format!("Left {skipped} saved destination(s) direct."),
                Some(format!("They cover {label}'s gateway.")),
            );
        }
        // A full tunnel takes everything but its own gateway and the LAN.
        let full_except = (self.learning(name) == crate::policy::Learning::FullTunnel).then(|| {
            let local = crate::probe::Local::load();
            let mut v: Vec<Target> = local.networks();
            v.extend(local.networks6());
            v.extend(info.gateways().0.into_iter().map(Target::host));
            v
        });
        self.routing
            .up(&Plan {
                name,
                index,
                device: &info.device,
                timeout: self.timeout_for(name),
                dns: &info.dns,
                dns6: &info.dns6,
                pinned: &pinned,
                learned: &learned,
                full_except: full_except.as_deref(),
                ipv6: info.address6.is_some(),
                address: info.address,
                address6: info.address6.map(|(a, _)| a),
            })
            .await?;
        self.set_routed(name, true);
        self.routing.public_up(self.cfg.probing).await?;
        self.sync_syn_race().await;
        // A tunnel that just came up may know names that failed before.
        self.unknown.lock().unwrap().clear();
        Ok(pinned.len() + learned.len())
    }

    /// Another program may rewrite a tunnel's DNS settings in resolved:
    /// openvpn3 does, for all its devices, when one of its sessions
    /// reconnects (its domains as search domains, every name to it), which
    /// sent every name to that company and undid "routed before the first
    /// packet". Crake's own are put back.
    pub(super) async fn keep_dns_links(&self) {
        let up: Vec<(String, String, TunnelInfo)> = {
            let down = self.dns_down.lock().unwrap();
            self.tunnels
                .lock()
                .unwrap()
                .iter()
                .filter(|(n, e)| e.state == TunnelState::Connected && !down.contains_key(*n))
                .filter_map(|(n, e)| {
                    Some((n.clone(), e.config.display().to_owned(), e.info.clone()?))
                })
                .collect()
        };
        for (name, label, info) in up {
            let domains = self.domains(&name);
            let everything = self.learning(&name) == crate::policy::Learning::FullTunnel;
            if info.servers.is_empty() || (domains.is_empty() && !everything) {
                continue;
            }
            if !self
                .resolved
                .link_as_set(&info.device, &domains, everything)
                .await
            {
                tracing::info!(
                    "{label}: its DNS settings were changed elsewhere; Crake's are back"
                );
                self.register_dns(&name, &label, &info, &domains).await;
            }
        }
    }

    /// Hand the tunnel's DNS servers and domains to systemd-resolved. Done after
    /// the routing is in place, so the first answer is already caught.
    pub(super) async fn register_dns(
        &self,
        name: &str,
        label: &str,
        info: &TunnelInfo,
        domains: &[String],
    ) {
        let everything = self.learning(name) == crate::policy::Learning::FullTunnel;
        let servers = &info.servers;
        if servers.is_empty() || (domains.is_empty() && !everything) {
            // Names found through it all the same failed until now.
            timed(name, Step::DnsFlush, self.resolved.flush()).await;
            return;
        }
        let set = self
            .resolved
            .set_link(&info.device, servers, domains, everything);
        let res = timed(name, Step::DnsToSystem, set).await;
        // Forget answers cached while the tunnel was off (failures included).
        timed(name, Step::DnsFlush, self.resolved.flush()).await;
        timed(name, Step::DnsEncrypted, self.say_if_dns_is_encrypted()).await;
        if let Err(e) = res {
            tracing::error!("registering {label}'s DNS: {e:#}");
            self.log.system(
                Some(name),
                format!("Couldn't hand {label}'s DNS to the system."),
                Some(format!("Names under its domains won't resolve. {e:#}")),
            );
        }
    }

    /// Public DNS sent encrypted (DNS over TLS) is out of Crake's sight: it
    /// can't tell when public DNS doesn't know a name, so the tunnels
    /// aren't asked about it. Said once, when a tunnel's DNS is first
    /// registered.
    async fn say_if_dns_is_encrypted(&self) {
        use std::sync::atomic::Ordering;
        if self.encrypted_dns_said.load(Ordering::Relaxed) || !self.resolved.encrypts_dns().await {
            return;
        }
        self.encrypted_dns_said.store(true, Ordering::Relaxed);
        self.log.system(
            None,
            "This computer encrypts its DNS (DNS over TLS).",
            Some(ENCRYPTED_DNS.into()),
        );
    }

    pub(super) async fn remove_routing(&self, name: &str) {
        let _ops = self.ops.lock().await;
        if !self.is_routed(name) {
            return;
        }
        if let Err(error) = self.sync_learned(name).await {
            self.log.system(
                Some(name),
                "Crake couldn’t confirm the saved hosts before disconnecting.",
                Some(error.to_string()),
            );
        }
        self.resolved.revert(&self.device_of(name)).await;
        self.dns_misses.lock().unwrap().remove(name);
        if self.dns_down.lock().unwrap().remove(name).is_some() {
            self.apply_keep().await;
        }
        let Ok(Found { index, .. }) = self.entry(name) else {
            return;
        };
        let device = self
            .tunnels
            .lock()
            .unwrap()
            .get(name)
            .and_then(|e| e.info.as_ref().map(|i| i.device.clone()));
        if let Err(e) = self.routing.down(name, index, device.as_deref()).await {
            tracing::error!("removing routing for {name}: {e:#}");
        }
        self.set_routed(name, false);
        self.sync_syn_race().await;
        let any_left = self.tunnels.lock().unwrap().values().any(|e| e.routed);
        if !any_left && let Err(e) = self.routing.public_down().await {
            tracing::error!("removing the public DNS watch: {e:#}");
        }
        // Answers from this tunnel's DNS are no use any more.
        self.resolved.flush().await;
    }

    /// Pull learned hosts' expiry back from the kernel, where traffic refreshes
    /// it. Hosts the kernel has expired are dropped.
    pub(super) async fn sync_learned(&self, name: &str) -> Result<()> {
        if !self.is_routed(name) {
            return Ok(());
        }
        if let Some(kernel) = self.kernel_learned(name).await {
            self.hosts.lock().unwrap().edit(|store| {
                refresh(&mut store.tunnel(name).learned, kernel);
                Ok(())
            })?;
        }
        Ok(())
    }

    async fn refresh_on_connect(&self, name: &str) {
        if let Some(kernel) = self.kernel_learned(name).await {
            refresh(&mut self.hosts.lock().unwrap().tunnel(name).learned, kernel);
        }
    }

    async fn kernel_learned(&self, name: &str) -> Option<KernelExpiry> {
        #[cfg(test)]
        if let Some(given) = TEST_KERNEL.take() {
            return Some(given);
        }
        match self.routing.read_learned(name).await {
            Ok(entries) => entries.map(KernelExpiry),
            Err(e) => {
                tracing::warn!("reading learned hosts for {name}: {e:#}");
                None
            }
        }
    }
}

// practices-allow types: native read_learned returns address and seconds remaining
pub(super) struct KernelExpiry(pub(super) Vec<(IpAddr, u64)>);

#[cfg(test)]
thread_local! {
    /// What the next read finds: only Linux's kernel keeps an expiry, and
    /// tests change no kernel.
    pub(super) static TEST_KERNEL: std::cell::Cell<Option<KernelExpiry>> =
        const { std::cell::Cell::new(None) };
}

fn refresh(learned: &mut BTreeMap<IpAddr, u64>, kernel: KernelExpiry) {
    let now = hosts::now();
    let old = std::mem::take(learned);
    for (addr, expires) in kernel.0 {
        let exp = if expires > 0 {
            now + expires
        } else {
            old.get(&addr).copied().unwrap_or(now)
        };
        learned.insert(addr, exp);
    }
}
