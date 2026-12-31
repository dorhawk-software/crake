//! Undo and Move answer one line of the log. The file proves nothing: it can
//! be old, restored or edited. So a decision counts only when this run of
//! craked made it, it's the last one for its hosts, and its tunnels haven't
//! been changed, replaced or reconnected since. Until blocking is proven on
//! each system, a decision that passes is still refused
//! (docs/engineering/route-transfer-proposal.md).
use super::host_ops::Carried;
use super::*;
use std::collections::VecDeque;

/// As many decisions as the app's log shows.
const KEPT: usize = 5000;
pub(super) const STALE: &str = "That route has changed. Check the log before changing it.";

/// When a decision was made, as its line in the log says: what names it.
#[derive(Clone, Debug, PartialEq, serde::Deserialize, zbus::zvariant::Type)]
#[serde(transparent)]
pub struct Made(pub String);

/// A tunnel as it was when a decision was made.
struct Endpoint {
    name: String,
    generation: Arc<()>,
    /// How often it had come up, on whichever device.
    ups: u64,
}

struct Decision {
    made: Made,
    kind: LogKind,
    addrs: Vec<IpAddr>,
    source: Endpoint,
    others: Vec<Endpoint>,
}

#[derive(Default)]
pub(super) struct Issued(VecDeque<Decision>);

impl Issued {
    fn add(&mut self, new: Decision) {
        if matches!(new.kind, LogKind::Routed | LogKind::Undone) {
            self.0
                .retain(|d| !d.addrs.iter().any(|a| new.addrs.contains(a)));
        }
        if self.0.len() == KEPT {
            self.0.pop_front();
        }
        self.0.push_back(new);
    }

    /// The one made then. Two at the same moment name neither.
    fn find(&self, made: &Made, kind: LogKind) -> Option<&Decision> {
        let mut then = self.0.iter().filter(|d| d.made == *made);
        let one = then.next().filter(|d| d.kind == kind)?;
        then.next().is_none().then_some(one)
    }
}

impl Manager {
    /// Log a decision that can be answered later.
    pub(super) fn issue(&self, entry: LogEntry) {
        if let Some(decision) = self.decision_of(&entry) {
            self.issued.lock().unwrap().add(decision);
        }
        self.log.append(entry);
    }

    fn decision_of(&self, entry: &LogEntry) -> Option<Decision> {
        let others = entry.others.iter().map(|name| self.endpoint(name));
        Some(Decision {
            made: Made(entry.ts.clone()),
            kind: entry.kind,
            addrs: entry
                .hosts
                .iter()
                .map(|h| h.parse().ok())
                .collect::<Option<_>>()?,
            source: self.endpoint(entry.tunnel.as_deref()?)?,
            others: others.collect::<Option<_>>()?,
        })
    }

    fn endpoint(&self, name: &str) -> Option<Endpoint> {
        let tunnels = self.tunnels.lock().unwrap();
        let e = tunnels.get(name)?;
        Some(Endpoint {
            name: name.to_owned(),
            generation: e.generation.clone(),
            ups: e.ups,
        })
    }

    /// `end` is connected, and still the tunnel it was.
    fn unchanged(&self, end: &Endpoint) -> bool {
        let tunnels = self.tunnels.lock().unwrap();
        tunnels.get(&end.name).is_some_and(|e| {
            e.state == TunnelState::Connected
                && e.routed
                && e.lost_at.is_none()
                && Arc::ptr_eq(&e.generation, &end.generation)
                && e.ups == end.ups
        })
    }

    /// Every host of `d` still goes through its tunnel because Crake learned
    /// it, not because it's pinned.
    fn carried(&self, d: &Decision) -> bool {
        let store = self.hosts.lock().unwrap();
        store.tunnels.get(&d.source.name).is_some_and(|th| {
            d.addrs
                .iter()
                .all(|a| th.learned.contains_key(a) && !th.pinned.iter().any(|p| p.contains(*a)))
        })
    }

    /// Whether `d` still holds.
    fn holds(&self, d: &Decision) -> bool {
        self.carried(d) && self.unchanged(&d.source) && d.others.iter().all(|o| self.unchanged(o))
    }

    /// Send the hosts of one routed decision direct.
    pub async fn undo_at(&self, made: &Made) -> Result<String> {
        let _ops = self.ops.lock().await;
        let issued = self.issued.lock().unwrap();
        let d = issued.find(made, LogKind::Routed).context(STALE)?;
        if !self.holds(d) {
            bail!(STALE)
        }
        bail!(crake_proto::route_actions_paused())
    }

    /// Send the hosts of one "answers too" through the other tunnel.
    pub async fn move_at(&self, made: &Made, to_name: &str) -> Result<String> {
        let _ops = self.ops.lock().await;
        let issued = self.issued.lock().unwrap();
        let d = issued.find(made, LogKind::System).context(STALE)?;
        if !self.holds(d) || !d.others.iter().any(|o| o.name == to_name) {
            bail!(STALE)
        }
        let carried = Carried {
            from_name: &d.source.name,
            addrs: &d.addrs,
        };
        self.may_carry(to_name, &carried)?;
        bail!(crake_proto::route_actions_paused())
    }
}
