//! What the user does with hosts: add (by address or name), pin, unpin,
//! forget, undo, redo, move; and the list tunnel detail shows.

use super::*;
use crate::added::What;
use crate::hosts::{Forgot, RouteEdit, Taken};

fn forget_routes(
    th: &mut TunnelHosts,
    t: Target,
    retry: Option<RouteEdit>,
    label: &str,
) -> Result<Forgot> {
    let pinned = th.pinned.remove(&t);
    let learned = t.is_host() && th.learned.remove(&t.addr()).is_some();
    if !pinned && !learned {
        if let Some(RouteEdit::Forget(previous)) = retry {
            return Ok(previous);
        }
        bail!("{t} isn't sent through {label}.");
    }
    if t.is_host() {
        th.names.remove(&t.addr());
        th.learned_how.remove(&t.addr());
        for added in &mut th.added {
            added.addrs.remove(&t.addr());
        }
    }
    Ok(Forgot { pinned, learned })
}

/// Hosts, and the tunnel that carries them.
pub(super) struct Carried<'a> {
    pub from_name: &'a str,
    pub addrs: &'a [IpAddr],
}

impl Manager {
    /// Refuse what's on the never list, and what a managed tunnel's policy
    /// doesn't allow, in its words.
    pub(super) fn check_scope(
        &self,
        name: &str,
        label: &str,
        t: Target,
        dns_name: Option<&str>,
    ) -> Result<()> {
        use crate::policy::Learning;
        self.refuse_never(name, &t, |never| never.keeps(t, dns_name).contains(&t))?;
        let (learning, org) = {
            let map = self.tunnels.lock().unwrap();
            let Some(m) = map.get(name).and_then(|e| e.config.managed.clone()) else {
                return Ok(());
            };
            (m.learning, m.organisation)
        };
        let ok = if t.is_host() {
            learning.allows(dns_name, t.addr())
        } else {
            learning.allows_target(t)
        };
        match learning {
            Learning::Anything => Ok(()),
            _ if ok => Ok(()),
            Learning::FullTunnel => bail!("Everything already goes through {label} (full tunnel)."),
            Learning::Only { names, nets, .. } => {
                let scope = crate::policy::scope(&names, &nets);
                bail!("{org} only allows {scope} through {label}.")
            }
        }
    }

    /// Send one host through the tunnel until it has gone unused for the expiry time.
    pub async fn add_host(&self, name: &str, input: &str) -> Result<String> {
        let what: What = input.parse()?;
        let What::Target(t) = what else {
            let said = self.add(name, &what).await?;
            self.find_added(name, &what).await;
            return Ok(said);
        };
        let _ops = self.ops.lock().await;
        let Guarded {
            label,
            gateways: gw,
        } = self.prepare(name)?;
        if !t.is_host() {
            bail!("Only single hosts are learned. To send {t} through {label}, pin it.");
        }
        guard(&label, t, &gw)?;
        self.check_scope(name, &label, t, None)?;
        if let Some(owner) = self.owner_of(t.addr(), name) {
            let owner = self.label(&owner);
            bail!(
                "{t} already goes through {owner}. One address goes through one tunnel at a time: forget it there first."
            );
        }
        let expiry = self.expiry_sentence(name);
        {
            let store = self.hosts.lock().unwrap();
            if store
                .tunnels
                .get(name)
                .is_some_and(|th| th.pinned.contains(&t))
            {
                bail!("{t} is already pinned to {label}.");
            }
        }
        self.learn_one(name, t.addr(), None, hosts::How::You)
            .await?;
        let msg = format!("Sent {t} through {label}.");
        self.record_hosts(
            LogKind::Routed,
            name,
            &msg,
            format!("You added it. {expiry}"),
            vec![t.addr().to_string()],
        );
        Ok(msg)
    }

    /// Put one host in the learned set (fresh expiry). Caller holds `ops`.
    /// `how` is kept with when, for tunnel detail.
    pub(super) async fn learn_one(
        &self,
        name: &str,
        addr: impl Into<std::net::IpAddr>,
        dns_name: Option<&str>,
        how: hosts::How,
    ) -> Result<()> {
        let addr = addr.into();
        let published = self.hosts.lock().unwrap().publish(|store| {
            let th = store.tunnel(name);
            // Only an explicit address addition overrides a direct exception.
            if how == hosts::How::You {
                th.direct.remove(&addr);
            }
            th.learn(
                addr,
                how.word(),
                Duration::from_secs(self.timeout_for(name)),
            );
            if let Some(n) = dns_name {
                th.names.insert(addr, n.to_owned());
            }
            Ok(())
        })?;
        if self.is_routed(name) {
            self.routing
                .add_learned(name, addr, self.timeout_for(name))
                .await?;
        }
        published.durability
    }

    /// Legacy actions have no decision identity. Even an exact address
    /// match can refer to an earlier owner. Never translate Undo to Forget.
    pub async fn undo(&self, name: &str, inputs: &[&str]) -> Result<String> {
        self.entry(name)?;
        if inputs.is_empty() {
            bail!("Which host?")
        }
        bail!(crake_proto::route_actions_paused())
    }

    /// Preserve validation errors for old callers. No remove-first move
    /// can guarantee that packets stay inside a tunnel.
    pub async fn move_hosts(&self, from: &str, to: &str, inputs: &[&str]) -> Result<String> {
        self.entry(from)?;
        let label = self.prepare(to)?.label;
        let carried = Carried {
            from_name: from,
            addrs: &hosts_of(inputs, &label)?,
        };
        self.may_carry(to, &carried)?;
        bail!(crake_proto::route_actions_paused())
    }

    /// Whether `to_name` may carry these hosts: its scope and policy allow
    /// them, none is its own gateway, and none is on the never list.
    pub(super) fn may_carry(&self, to_name: &str, hosts: &Carried<'_>) -> Result<()> {
        let Guarded { label, gateways } = self.prepare(to_name)?;
        for &addr in hosts.addrs {
            let t = Target::host(addr);
            guard(&label, t, &gateways)?;
            let known = th_name(&self.hosts.lock().unwrap(), hosts.from_name, addr);
            self.check_scope(to_name, &label, t, known.as_deref())?;
        }
        Ok(())
    }

    /// A replay could override a newer direct exception or re-add a name.
    pub async fn redo(&self, name: &str, inputs: &[&str]) -> Result<String> {
        if let [one] = inputs
            && let Ok(what) = one.parse::<What>()
            && matches!(what, What::Name(_) | What::Like(_))
        {
            bail!(crake_proto::route_actions_paused())
        }
        let Guarded {
            label,
            gateways: gw,
        } = self.prepare(name)?;
        let addrs = hosts_of(inputs, &label)?;
        for a in &addrs {
            guard(&label, Target::host(*a), &gw)?;
            let known = th_name(&self.hosts.lock().unwrap(), name, *a);
            self.check_scope(name, &label, Target::host(*a), known.as_deref())?;
        }
        bail!(crake_proto::route_actions_paused())
    }

    /// Keep a host or network on the tunnel until unpinned.
    pub async fn pin(&self, name: &str, input: &str) -> Result<String> {
        let _ops = self.ops.lock().await;
        let Guarded {
            label,
            gateways: gw,
        } = self.prepare(name)?;
        let t: Target = input.parse()?;
        guard(&label, t, &gw)?;
        self.check_scope(name, &label, t, None)?;
        let published = self
            .hosts
            .lock()
            .unwrap()
            .route_edit(name, t, |th, retry| {
                if !th.pinned.insert(t) {
                    if let Some(previous) = retry {
                        return Ok(previous);
                    }
                    bail!("{t} is already pinned to {label}.");
                }
                if t.is_host() {
                    th.direct.remove(&t.addr());
                }
                Ok(RouteEdit::Pin {
                    learned: t.is_host() && th.learned.remove(&t.addr()).is_some(),
                })
            })?;
        if self.is_routed(name) {
            self.route_pin(name, t).await?;
            if matches!(published.value, RouteEdit::Pin { learned: true }) {
                self.routing.remove_learned(name, t.addr()).await?;
            }
        }
        published.durability?;
        let msg = format!("Pinned {t} to {label}.");
        self.record(
            LogKind::Routed,
            name,
            &msg,
            "It stays until you unpin it.".into(),
        );
        Ok(msg)
    }

    /// The tunnel's pins that are routed (`apply_routing` leaves out those
    /// that would cover its gateway), less what the never list keeps direct.
    pub(super) fn pins(&self, name: &str) -> Result<Vec<Target>> {
        let never = self.never_through(name);
        self.pins_under(name, &never)
    }

    pub(super) fn pins_under(
        &self,
        name: &str,
        never: &crate::settings::Never,
    ) -> Result<Vec<Target>> {
        let Guarded { label, gateways } = self.prepare(name)?;
        let mut store = self.hosts.lock().unwrap();
        let t = store.tunnel(name);
        let ok = |x: &Target| guard(&label, *x, &gateways).is_ok();
        let pins: Vec<Target> = t.pinned.iter().copied().filter(ok).collect();
        Ok(never_list::without(never, &pins, &t.names))
    }

    /// Unpin. A host goes back to being learned (and expires); a network goes direct.
    pub async fn unpin(&self, name: &str, input: &str) -> Result<String> {
        let _ops = self.ops.lock().await;
        let label = self.prepare(name)?.label;
        let t: Target = input.parse()?;
        // On the never list it isn't learned again.
        let learned = t.is_host() && self.never_keeps(name, t).is_empty();
        let published = self.hosts.lock().unwrap().publish(|store| {
            let th = store.tunnel(name);
            th.uncertain.remove(&t);
            if !th.pinned.remove(&t) {
                bail!("{t} isn't pinned to {label}.");
            }
            th.added.retain(|a| a.what != What::Target(t));
            if learned {
                th.learned
                    .insert(t.addr(), hosts::now() + self.timeout_for(name));
            }
            Ok(())
        })?;
        if self.is_routed(name) {
            if learned {
                self.routing
                    .add_learned(name, t.addr(), self.timeout_for(name))
                    .await?;
            }
            self.unroute_pin(name, t).await?;
        }
        published.durability?;
        let msg = format!("Unpinned {t} from {label}.");
        let reason = if learned {
            self.expiry_sentence(name)
        } else {
            "It goes direct again.".to_owned()
        };
        self.record(LogKind::Undone, name, &msg, reason);
        Ok(msg)
    }

    /// Stop sending a host or network through the tunnel, now.
    pub async fn forget(&self, name: &str, input: &str) -> Result<String> {
        // A short name chosen for it (tunnel detail's Short names).
        if input.parse::<Target>().is_err()
            && let Some(msg) = self.forget_short_name(name, input).await
        {
            return Ok(msg);
        }
        if dns::short_name(&dns::normalize(input)) {
            bail!(crake_proto::forget_uncertain());
        }
        let what: What = input.parse()?;
        if let Some(gone) = self.forget_added(name, &what).await {
            return gone;
        }
        match what {
            What::Target(target) => self.forget_target(name, target).await,
            What::Name(_) | What::Like(_) => {
                bail!("{what} isn't sent through {}.", self.label(name))
            }
        }
    }

    async fn forget_target(&self, name: &str, t: Target) -> Result<String> {
        let _ops = self.ops.lock().await;
        let label = self.prepare(name)?.label;
        let published = self
            .hosts
            .lock()
            .unwrap()
            .route_edit(name, t, |th, retry| forget_routes(th, t, retry, &label))?;
        let Forgot {
            pinned: was_pinned,
            learned: was_learned,
        } = published.value;
        if self.is_routed(name) {
            if was_pinned {
                self.unroute_pin(name, t).await?;
            }
            if was_learned {
                self.routing.remove_learned(name, t.addr()).await?;
            }
        }
        // Forgotten, not forbidden (that's Undo): the next visit is a first
        // one. Probed again even if it was probed moments ago, and its name
        // asked of DNS again rather than taken from the system's cache, so
        // it's routed before the first packet again, under its name.
        self.probed.lock().unwrap().retain(|a, _| !t.contains(*a));
        self.resolved.flush().await;
        // Open connections to it end, so apps open new ones (a browser
        // reusing a keep-alive connection would wait on it).
        crate::conntrack::close_to(t).await;
        published.durability?;
        let msg = format!("Stopped sending {t} through {label}.");
        self.record(
            LogKind::Undone,
            name,
            &msg,
            "You forgot it. Next time it's needed, Crake finds out again.".into(),
        );
        Ok(msg)
    }

    /// Tunnel detail's "Forget all…": everything learned for the tunnel
    /// goes, and what was sent direct with Undo, so Crake learns from
    /// scratch as hosts are used. Pinned hosts stay, and what you added.
    pub async fn forget_learned(&self, name: &str) -> Result<String> {
        let _ops = self.ops.lock().await;
        let label = self.prepare(name)?.label;
        let hosts::Published {
            value: Taken { learned, direct },
            durability,
        } = self.hosts.lock().unwrap().publish(|store| {
            let taken = store.tunnel(name).take_learned();
            if taken.learned.is_empty() && taken.direct.is_empty() {
                bail!("Crake hasn't learned anything for {label}.");
            }
            Ok(taken)
        })?;
        if self.is_routed(name) {
            for a in &learned {
                self.routing.remove_learned(name, *a).await?;
            }
        }
        // As forgetting one does: the next visit is a first one, probed
        // and looked up afresh, on new connections.
        self.probed
            .lock()
            .unwrap()
            .retain(|a, _| !learned.contains(a) && !direct.contains(a));
        self.resolved.flush().await;
        for a in &learned {
            crate::conntrack::close_to(Target::host(*a)).await;
        }
        durability?;
        let n = learned.len();
        let msg = format!(
            "Forgot the {n} host{} Crake learned for {label}.",
            if n == 1 { "" } else { "s" }
        );
        self.log.system(
            Some(name),
            msg.clone(),
            Some("You asked for it. Crake learns them again as they're used.".into()),
        );
        Ok(msg)
    }

    /// Pinned first, then learned hosts with time left. What you added is
    /// listed on its own (`added`).
    pub async fn hosts(&self, name: &str) -> Result<Vec<HostRow>> {
        let _ops = self.ops.lock().await;
        self.entry(name)?;
        self.sync_learned(name).await?;
        let now = hosts::now();
        let store = self.hosts.lock().unwrap();
        let Some(t) = store.tunnels.get(name) else {
            return Ok(Vec::new());
        };
        let seen = crate::host_names::SeenNames::of(t, now);
        let named = |a: IpAddr| seen.names(a, t.names.get(&a));
        let how = |a: IpAddr| t.learned_how.get(&a).cloned();
        let forgets = self.forget_after(name).is_some();
        let timeout = self.timeout_for(name);
        let yours = t.added_addrs();
        let added = |p: &&Target| !t.added.iter().any(|a| a.what == What::Target(**p));
        let pinned = t.pinned.iter().filter(added).map(|p| HostRow {
            target: *p,
            names: if p.is_host() {
                named(p.addr())
            } else {
                crate::host_names::Names::default()
            },
            pinned: true,
            expires_in: None,
            direct: false,
            learned: if p.is_host() { how(p.addr()) } else { None },
            used_ago: None,
        });
        let learned = t
            .learned_remaining(now)
            .into_iter()
            .filter(|(a, _)| !yours.contains(a))
            .map(|(a, left)| HostRow {
                target: Target::host(a),
                names: named(a),
                pinned: false,
                expires_in: Some(left),
                direct: false,
                learned: how(a),
                used_ago: forgets.then(|| timeout.saturating_sub(left)),
            });
        let direct = t.direct.iter().map(|a| HostRow {
            target: Target::host(*a),
            names: named(*a),
            pinned: false,
            expires_in: None,
            direct: true,
            learned: None,
            used_ago: None,
        });
        Ok(pinned.chain(learned).chain(direct).collect())
    }
}

/// Single hosts from user input.
pub(super) fn hosts_of(inputs: &[&str], label: &str) -> Result<Vec<IpAddr>> {
    let mut out = Vec::new();
    for i in inputs {
        let t: Target = i.parse()?;
        if !t.is_host() {
            bail!(
                "Only single hosts can be undone. To stop sending {t} through {label}, forget it."
            );
        }
        out.push(t.addr());
    }
    if out.is_empty() {
        bail!("Which host?");
    }
    Ok(out)
}

/// Nothing that would break the machine, and nothing that covers the tunnel's
/// own gateway (that would cut the tunnel off).
pub(super) fn guard(label: &str, t: Target, gateways: &crate::info::Gateways) -> Result<()> {
    t.check_routable()?;
    if let Some(gw) = gateways.covered_by(t) {
        bail!(
            "{t} covers {label}'s gateway ({gw}). Sending it through {label} would cut the tunnel off."
        );
    }
    Ok(())
}
