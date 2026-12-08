//! How long each step of bringing a tunnel up took, said in craked's log
//! when it's slow. The user's Windows VM (2026-12-07): openvpn's hook took
//! 16-25 s on a reconnect, 2.1 s that morning, and craked's log said
//! nothing about where (docs/engineering/not-now.md).

use std::future::Future;
use std::time::{Duration, Instant};

/// A step this slow is said at INFO, which every log keeps.
const SLOW: Duration = Duration::from_secs(1);

/// `work`, as `step` of bringing `tunnel` up, its time said if slow.
// practices-allow types: a tunnel's name, as the manager keys it
pub(super) async fn timed<T>(tunnel: &str, step: Step, work: impl Future<Output = T>) -> T {
    let started = Instant::now();
    let out = work.await;
    let took = started.elapsed();
    match said(step, took) {
        Some(line) => tracing::info!(tunnel, "{line}"),
        None => tracing::debug!(tunnel, "{} took {took:.1?}", step.what()),
    }
    out
}

/// The steps between the engine's hook and "up".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    Address,
    Routes,
    SynRace,
    DnsToSystem,
    DnsFlush,
    DnsEncrypted,
    KeptPrivate,
}

impl Step {
    fn what(self) -> &'static str {
        match self {
            Self::Address => "setting its address",
            Self::Routes => "its routes",
            Self::SynRace => "the first-SYN race's sets",
            Self::DnsToSystem => "handing its DNS to the system",
            Self::DnsFlush => "flushing the system's DNS cache",
            Self::DnsEncrypted => "checking whether DNS is encrypted",
            Self::KeptPrivate => "the names kept private",
        }
    }
}

/// The line for a step that took `took`, if that's slow.
fn said(step: Step, took: Duration) -> Option<String> {
    (took >= SLOW).then(|| format!("slow to come up: {} took {took:.1?}", step.what()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_slow_step_is_said() {
        assert_eq!(said(Step::DnsFlush, Duration::from_millis(300)), None);
        assert_eq!(
            said(Step::DnsToSystem, Duration::from_millis(15_400)).as_deref(),
            Some("slow to come up: handing its DNS to the system took 15.4s")
        );
    }

    #[tokio::test]
    async fn the_work_is_done_and_its_answer_kept() {
        assert_eq!(timed("acme", Step::Routes, async { 3 }).await, 3);
    }
}
