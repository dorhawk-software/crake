//! "Never send through a tunnel" applied to what already goes through one.
//! Until 2026-12-31 the list only stopped new hosts from being learned: one
//! learned, pinned or added before stayed in its tunnel (issue #35). It
//! wins at once now. A learned host is let go; what you pinned or added is
//! kept, unused until you take it off the list.

use std::collections::BTreeSet;

use super::*;
use crate::settings::Never;

/// What becomes of something that stopped going through its tunnel, if you
/// pinned or added it.
const PINS_WAIT: &str = "What you pinned or added is kept, and works again once you take it off \
     that list.";

/// Whose list it is: Settings', for every tunnel, or the tunnel's own
/// ("Never send through Nordbank", issue #36).
#[derive(Debug, Clone, Copy)]
enum Whose {
    Everywhere,
    Tunnel,
}

impl Whose {
    /// The list, in a sentence about the tunnel `label`.
    fn list(self, label: &str) -> String {
        match self {
            Self::Everywhere => "your list of what never goes through a tunnel".into(),
            Self::Tunnel => format!("your list of what never goes through {label}"),
        }
    }

    /// Where it's changed.
    fn place(self) -> &'static str {
        match self {
            Self::Everywhere => "Settings, Learning",
            Self::Tunnel => "Edit, Routing",
        }
    }
}

/// What a change of a list did to a tunnel's destinations.
struct Changed {
    stopped: BTreeSet<String>,
    /// Some of them are pinned or added: kept, unused.
    pins_wait: bool,
    back: BTreeSet<String>,
}

/// `pins` less what the never list keeps direct: a pinned network goes
/// around a listed host in it.
pub(super) fn without(
    never: &Never,
    pins: &[Target],
    names: &BTreeMap<IpAddr, String>,
) -> Vec<Target> {
    let parts = pins.iter().flat_map(|pin| {
        let name = names.get(&pin.addr()).map(String::as_str);
        left(*pin, &never.keeps(*pin, name))
    });
    parts.collect::<BTreeSet<_>>().into_iter().collect()
}

/// `pin` less `direct`.
fn left(pin: Target, direct: &BTreeSet<Target>) -> BTreeSet<Target> {
    direct.iter().fold(BTreeSet::from([pin]), |parts, out| {
        parts.iter().flat_map(|part| part.without(*out)).collect()
    })
}

impl Manager {
    /// On the "never send through a tunnel" list?
    pub(super) fn never(&self, name: Option<&str>, addr: impl Into<IpAddr>) -> bool {
        self.settings.lock().unwrap().never().covers(name, addr)
    }

    /// What never goes through `tunnel`: Settings' list, which holds for
    /// every tunnel, and its own.
    // practices-allow types: a tunnel's name, the key every Manager call takes
    pub(super) fn never_through(&self, tunnel: &str) -> crate::settings::Never {
        let everywhere = self.settings.lock().unwrap().never();
        everywhere.and(&self.excepted(tunnel))
    }

    /// What you left out of `tunnel`'s own list.
    // practices-allow types: a tunnel's name, the key every Manager call takes
    pub(super) fn excepted(&self, tunnel: &str) -> crate::settings::Never {
        let map = self.tunnels.lock().unwrap();
        map.get(tunnel)
            .and_then(|e| e.config.own.as_ref())
            .map(crate::own::OwnTunnel::excepted)
            .unwrap_or_default()
    }

    /// The part of `pin` the never list keeps direct.
    pub(super) fn never_keeps(&self, name: &str, pin: Target) -> BTreeSet<Target> {
        let known = th_name(&self.hosts.lock().unwrap(), name, pin.addr());
        self.never_through(name).keeps(pin, known.as_deref())
    }

    /// Refuses `what` when a list of what never goes through `name` has it,
    /// and says which list.
    pub(super) fn refuse_never(
        &self,
        name: &str,
        what: &dyn std::fmt::Display,
        has: impl Fn(&Never) -> bool,
    ) -> Result<()> {
        let everywhere = self.settings.lock().unwrap().never();
        let whose = if has(&everywhere) {
            Whose::Everywhere
        } else if has(&self.excepted(name)) {
            Whose::Tunnel
        } else {
            return Ok(());
        };
        let list = whose.list(&self.label(name));
        bail!("{what} is on {list} ({}).", whose.place())
    }

    /// A pin just made, routed. Caller holds `ops`.
    pub(super) async fn route_pin(&self, name: &str, pin: Target) -> Result<()> {
        let pins = self.pins(name)?;
        for part in left(pin, &self.never_keeps(name, pin)) {
            self.routing.add_pinned(name, part, &pins).await?;
        }
        Ok(())
    }

    /// A pin just taken out, no longer routed but where another pin is.
    /// Caller holds `ops`.
    pub(super) async fn unroute_pin(&self, name: &str, pin: Target) -> Result<()> {
        let pins = self.pins(name)?;
        for part in left(pin, &self.never_keeps(name, pin)) {
            if !pins.contains(&part) {
                self.routing.remove_pinned(name, part, &pins).await?;
            }
        }
        Ok(())
    }

    /// The list changed from `was`: what it names now goes direct, and
    /// pins it named before are routed again.
    pub(super) async fn never_changed(&self, was: &Never) -> Result<()> {
        let _ops = self.ops.lock().await;
        let now = self.settings.lock().unwrap().never();
        let tunnels = self.hosts.lock().unwrap().tunnels.clone();
        for name in tunnels.keys() {
            let own = self.excepted(name);
            self.keep_direct(name, (&was.and(&own), &now.and(&own)), Whose::Everywhere)
                .await?;
        }
        // Asked again rather than taken from the system's cache: a name's
        // address in the tunnel is no use now.
        self.resolved.flush().await;
        Ok(())
    }

    /// The tunnel's own list changed from `was`, as Settings' does.
    pub(super) async fn excepted_changed(&self, name: &str, was: &Never) -> Result<()> {
        let _ops = self.ops.lock().await;
        let everywhere = self.settings.lock().unwrap().never();
        let now = self.never_through(name);
        self.keep_direct(name, (&everywhere.and(was), &now), Whose::Tunnel)
            .await?;
        self.resolved.flush().await;
        Ok(())
    }

    /// What the lists name changed (from, to), for the tunnel `name`.
    async fn keep_direct(
        &self,
        name: &str,
        (was, now): (&Never, &Never),
        whose: Whose,
    ) -> Result<()> {
        let pins: Vec<Target> = {
            let store = self.hosts.lock().unwrap();
            let pinned = store.tunnels.get(name).map(|t| t.pinned.clone());
            pinned.into_iter().flatten().collect()
        };
        let before = self.kept_direct(name, was, &pins);
        let hosts::Published {
            value: gone,
            durability,
        } = self
            .hosts
            .lock()
            .unwrap()
            .publish(|store| Ok(store.tunnel(name).take_never(now)))?;
        let after = self.kept_direct(name, now, &pins);
        if self.is_routed(name) {
            for addr in gone.keys() {
                self.routing.remove_learned(name, *addr).await?;
            }
            self.reroute_pins(name, was).await?;
        }
        let newly: BTreeSet<Target> = after.difference(&before).copied().collect();
        let left: BTreeSet<Target> = gone.keys().map(|a| Target::host(*a)).collect();
        for target in newly.union(&left) {
            self.probed
                .lock()
                .unwrap()
                .retain(|a, _| !target.contains(*a));
            crate::conntrack::close_to(*target).await;
        }
        durability?;
        let listed = newly.difference(&left).map(Target::to_string);
        let changed = Changed {
            stopped: gone.into_values().chain(listed).collect(),
            pins_wait: !newly.is_empty(),
            back: before.difference(&after).map(Target::to_string).collect(),
        };
        self.say_changed(name, &changed, whose);
        Ok(())
    }

    /// In the log: what goes direct now, and what goes through again.
    fn say_changed(&self, name: &str, changed: &Changed, whose: Whose) {
        let label = self.label(name);
        let list = whose.list(&label);
        if !changed.stopped.is_empty() {
            let msg = format!(
                "Stopped sending {} through {label}.",
                together(&changed.stopped)
            );
            let mut why = format!("It\u{2019}s on {list} ({}).", whose.place());
            if changed.pins_wait {
                why = format!("{why} {PINS_WAIT}");
            }
            self.record(LogKind::Undone, name, &msg, why);
        }
        if !changed.back.is_empty() {
            let msg = format!("Sending {} through {label} again.", together(&changed.back));
            let why = format!("It\u{2019}s no longer on {list}.");
            self.record(LogKind::Routed, name, &msg, why);
        }
    }

    /// What `never` keeps direct of `pins`.
    fn kept_direct(&self, name: &str, never: &Never, pins: &[Target]) -> BTreeSet<Target> {
        let store = self.hosts.lock().unwrap();
        let known = |pin: &Target| th_name(&store, name, pin.addr());
        pins.iter()
            .flat_map(|pin| never.keeps(*pin, known(pin).as_deref()))
            .collect()
    }

    /// The pins' routes as the list is now; `was`, as they are.
    async fn reroute_pins(&self, name: &str, was: &Never) -> Result<()> {
        let old: BTreeSet<Target> = self.pins_under(name, was)?.into_iter().collect();
        let pins = self.pins(name)?;
        let new: BTreeSet<Target> = pins.iter().copied().collect();
        for part in new.difference(&old) {
            self.routing.add_pinned(name, *part, &pins).await?;
        }
        for part in old.difference(&new) {
            self.routing.remove_pinned(name, *part, &pins).await?;
        }
        Ok(())
    }
}

/// One by its name; several counted.
fn together(names: &BTreeSet<String>) -> String {
    match names.first() {
        Some(one) if names.len() == 1 => one.clone(),
        _ => format!("{} destinations", names.len()),
    }
}
