//! craked's own looks at a host ("Check a host"): which local ports their
//! questions and connections leave from, so what comes back is let through
//! untouched. An app's answers are learned from and its failed connections
//! probed; a look changes nothing.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long a port is remembered: past the longest wait before a connection
/// without an answer is probed (`probe_wait_secs`, 5 s at most).
const KEPT: Duration = Duration::from_secs(30);

/// A local port, as the system numbers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Port(pub u16);

/// The ports looks left from, and when.
#[derive(Debug, Default)]
pub struct Looks(Mutex<HashMap<Port, Instant>>);

impl Looks {
    /// A look leaves from `port`, before its first packet does.
    pub fn leaves_from(&self, port: Port) {
        let mut ports = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        ports.retain(|_, at| at.elapsed() < KEPT);
        ports.insert(port, Instant::now());
    }

    /// Whether what left from `port` was a look.
    pub fn left_from(&self, port: Port) -> bool {
        let ports = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        ports.get(&port).is_some_and(|at| at.elapsed() < KEPT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_looks_port_is_known_and_an_apps_isnt() {
        let looks = Looks::default();
        looks.leaves_from(Port(50_001));
        assert!(looks.left_from(Port(50_001)));
        assert!(!looks.left_from(Port(50_002)));
    }
}
