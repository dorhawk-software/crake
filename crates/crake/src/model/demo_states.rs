//! The demo's states nothing in the sample reaches: Crake's service out of
//! reach, every way a tunnel's row reads, a command refused, a first day
//! with nothing decided (`CRAKE_DEMO=<one of them>`, as `cannot-start`).

use std::time::Instant;

use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error;

use super::{HostRow, Model, RowKind};
use crate::client::Tunnel;
use crate::service::{Stopped, Wanted};
use crake_proto::live::{Connection, Live};

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DemoState {
    /// Crake's service is being looked for.
    Looking,
    /// It isn't running; nothing says why.
    Stopped,
    /// macOS waits for the user to allow it.
    Approval,
    SwitchedOff,
    /// What Windows says of it.
    Denied,
    Missing,
    CannotStart,
    Late,
    Crashed,
    /// The service said no to something.
    Refused,
    /// Tunnel rows the sample doesn't have.
    Rows,
    /// Nothing decided yet.
    Nothing,
    /// Traffic: the connections can't be listed, none is open, or there
    /// are more than it lists.
    Unlisted,
    Idle,
    Crowded,
    /// ACME through a container, acme-vpn: connected, waiting for the
    /// sign-in inside, its VPN down there, the container stopped, or
    /// starting.
    Machine,
    MachineWaiting,
    MachineDown,
    MachineStopped,
    MachineStarting,
}

impl DemoState {
    /// The one CRAKE_DEMO names.
    pub fn asked() -> Option<Self> {
        let name = std::env::var("CRAKE_DEMO").ok()?;
        Self::deserialize(IntoDeserializer::<Error>::into_deserializer(name)).ok()
    }

    /// The demo in this state.
    pub fn of(self, mut m: Model) -> Model {
        match self {
            Self::Refused => {
                let said = "Turn ACME off to use Home lab. Both use 10.40.0.2 for DNS.";
                m.failed = Some((said.into(), Instant::now()));
            }
            Self::Rows => {
                rows(&mut m.tunnels);
                for hosts in m.host_rows.values_mut() {
                    hosts.extend([RowKind::Pinned, RowKind::Direct].map(of_kind));
                }
            }
            Self::Nothing => m.log.clear(),
            Self::Machine
            | Self::MachineWaiting
            | Self::MachineDown
            | Self::MachineStopped
            | Self::MachineStarting => {
                machine(self, &mut m.tunnels);
                m.log.extend(machine_said(self));
            }
            Self::Unlisted | Self::Idle | Self::Crowded => {}
            away => {
                m.tunnels.clear();
                m.reachable = match away {
                    Self::Looking => None,
                    _ => Some(false),
                };
                m.service = away.wanted();
                m.stopped = away.stopped();
            }
        }
        m
    }

    /// Traffic's counters, the sample's: none while the service is looked
    /// for.
    pub fn counters(self, mut live: Live) -> Option<Live> {
        match self {
            Self::Looking => return None,
            Self::Unlisted => live.connections = None,
            Self::Idle => live.connections = Some(vec![]),
            Self::Crowded => crowd(live.connections.as_mut().expect("the sample's")),
            _ => {}
        }
        Some(live)
    }

    fn wanted(self) -> Option<Wanted> {
        match self {
            Self::Approval => Some(Wanted::Approval),
            Self::SwitchedOff => Some(Wanted::SwitchedOff),
            _ => None,
        }
    }

    fn stopped(self) -> Option<Stopped> {
        Some(match self {
            Self::Denied => Stopped::Denied,
            Self::Missing => Stopped::Missing,
            // literal: the demo's sample (Windows' "a dependency is missing")
            Self::CannotStart => Stopped::NotStarted(Some(1075)),
            Self::Late => Stopped::NotStarted(None),
            Self::Crashed => Stopped::Crashed,
            _ => return None,
        })
    }
}

/// More destinations than Traffic's table and graph hold.
// literal: the sample's: how many, their ports, a few bytes a second each
fn crowd(connections: &mut Vec<Connection>) {
    for n in 1..=120_u16 {
        let mut one = connections[0].clone();
        one.sport = 50_000 + n;
        one.name = Some(format!("agent-{n}.build.acme.internal"));
        one.bytes /= u64::from(n) * 40;
        connections.push(one);
    }
}

/// A host the sample doesn't have.
fn of_kind(kind: RowKind) -> HostRow {
    let name = match kind {
        RowKind::Pinned => "ci.acme.internal",
        _ => "status.acme.example",
    };
    HostRow {
        target: "10.40.1.77".into(),
        name: Some(name.into()),
        kind,
        ..HostRow::default()
    }
}

/// The first tunnels' rows, in order: one whose DNS doesn't answer, one
/// connecting, one with a single host.
const ROWS: [fn(&mut Tunnel); 3] = [
    |t| t.dns_down = true,
    |t| {
        t.state = "connecting".into();
        t.since = 0;
    },
    |t| {
        t.state = "connected".into();
        t.hosts = 1;
    },
];

fn rows(tunnels: &mut [Tunnel]) {
    for (tunnel, row) in tunnels.iter_mut().zip(ROWS) {
        row(tunnel);
    }
}

/// ACME as a tunnel through the container acme-vpn, your profile's, in
/// the state asked for.
fn machine(state: DemoState, tunnels: &mut [Tunnel]) {
    let acme = tunnels
        .iter_mut()
        // practices-allow types: the demo's own tunnel, by its name
        .find(|t| t.name == "acme")
        .expect("the sample's ACME");
    acme.protocol = "link".into();
    acme.gateway = "container:acme-vpn".into();
    acme.managed = false;
    acme.managed_file.clear();
    acme.policy.clear();
    acme.transport.clear();
    acme.source = "app".into();
    acme.own.insert("mode".into(), "learn".into());
    // Its client signed in from Crake (CRAKE_SHOW=signin:acme, against
    // CRAKE_DOCKER).
    acme.own.insert("command".into(), "nbvpn connect".into());
    let up_an_hour_ago =
        jiff::Timestamp::now().as_second().max(0).unsigned_abs() - crate::units::SECS_PER_HOUR;
    (acme.state, acme.since) = match state {
        DemoState::MachineWaiting => ("connecting".into(), 0),
        DemoState::MachineDown | DemoState::MachineStopped | DemoState::MachineStarting => {
            ("connecting".into(), up_an_hour_ago)
        }
        _ => ("connected".into(), up_an_hour_ago),
    };
    acme.machine = match state {
        DemoState::MachineStopped => super::machine::Running::Stopped,
        DemoState::MachineStarting => super::machine::Running::Starting,
        _ => super::machine::Running::Unheard,
    };
}

/// What craked's log says of ACME through acme-vpn in that state.
// literal: craked's sentences (manager/link.rs), as the prototype has them
fn machine_said(state: DemoState) -> Vec<crake_proto::LogEntry> {
    // practices-allow types: a log line's two sentences, as craked writes them
    let said = |message: &str, why: &str| crake_proto::LogEntry {
        ts: jiff::Timestamp::now().to_string(),
        kind: crake_proto::LogKind::System,
        tunnel: Some("acme".into()),
        message: message.into(),
        reason: Some(why.into()),
        hosts: Vec::new(),
        others: Vec::new(),
        short: None,
        race: None,
        outage: None,
    };
    let up = said(
        "ACME connected.",
        "The VPN in acme-vpn is up. Names under acme.internal are asked there.",
    );
    let down = said(
        "The VPN in acme-vpn is down.",
        "What goes through ACME can\u{2019}t be reached until it\u{2019}s back. Everything else is as it was.",
    );
    match state {
        DemoState::MachineDown | DemoState::MachineStopped | DemoState::MachineStarting => {
            vec![up, down]
        }
        DemoState::Machine => vec![up],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_state_the_service_is_away_in_says_so() {
        let crashed = DemoState::Crashed.of(super::super::demo());
        assert!(crashed.tunnels.is_empty());
        assert_eq!(crashed.stopped, Some(Stopped::Crashed));
        let looking = DemoState::Looking.of(super::super::demo());
        assert_eq!(looking.reachable, None);
        let asked = DemoState::Approval.of(super::super::demo());
        assert_eq!(asked.service, Some(Wanted::Approval));
        let rows = DemoState::Rows.of(super::super::demo());
        assert!(rows.tunnels.iter().any(|t| t.dns_down));
    }
}
