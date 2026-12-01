//! The demo's states nothing in the sample reaches: Crake's service out of
//! reach, every way a tunnel's row reads, a command refused, a first day
//! with nothing decided (`CRAKE_DEMO=<one of them>`, as `cannot-start`).

use std::time::Instant;

use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error;

use super::Model;
use crate::client::Tunnel;
use crate::service::{Stopped, Wanted};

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
            Self::Rows => rows(&mut m.tunnels),
            Self::Nothing => m.log.clear(),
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
