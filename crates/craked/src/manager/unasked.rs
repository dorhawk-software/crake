//! Questions the tunnels' DNS isn't asked again for a while: what each of
//! them said no to, what answered nowhere through a tunnel, and, much
//! shorter, what one didn't answer.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use hickory_proto::rr::RecordType;

use crate::dns::Failure;

/// How long a name no tunnel knew stays unasked.
pub(super) const UNKNOWN_FOR: Duration = Duration::from_secs(300);
/// How long a name stays unasked when a tunnel's DNS didn't answer in time:
/// it may well know it (until 0.19.1 it counted as a no, so one slow moment
/// hid a company's name for 5 minutes). Not asked on each lookup, or a DNS
/// that's gone would hold back every name nobody knows.
const UNANSWERED_FOR: Duration = Duration::from_secs(5);
/// How long a name stays unasked when the address a tunnel's DNS gave for it
/// didn't answer through the tunnel (split-horizon): it may be the office's
/// only, or the tunnel had a slow moment. Until 2026-12-10 it counted as a
/// no for 5 minutes (a colleague's internal service went to its public
/// sign-in proxy instead). Checking holds the app's answer up to 2 s, so not
/// every few seconds either.
const UNREACHED_FOR: Duration = Duration::from_secs(60);

/// How asking the tunnels about a name went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Asked {
    AllAnswered,
    /// A tunnel's DNS answered, but its address didn't answer through it.
    Unreached,
    OneDidnt,
}

impl Asked {
    fn wait(self) -> Duration {
        match self {
            Self::AllAnswered => UNKNOWN_FOR,
            Self::Unreached => UNREACHED_FOR,
            Self::OneDidnt => UNANSWERED_FOR,
        }
    }

    /// With what another tunnel said: asked again as soon as either may
    /// answer otherwise.
    pub fn and(self, other: Self) -> Self {
        if other.wait() < self.wait() {
            other
        } else {
            self
        }
    }
}

/// What was asked.
#[derive(Debug, PartialEq, Eq, Hash)]
struct Question {
    name: String,
    qtype: RecordType,
}

impl From<&Failure> for Question {
    fn from(failure: &Failure) -> Self {
        Self {
            name: failure.name.clone(),
            qtype: failure.qtype,
        }
    }
}

/// The questions, each until when.
#[derive(Debug, Default)]
pub(super) struct Unasked {
    until: HashMap<Question, Instant>,
}

impl Unasked {
    pub fn has(&mut self, question: &Failure, now: Instant) -> bool {
        self.until.retain(|_, until| *until > now);
        self.until.contains_key(&question.into())
    }

    /// How long until the question is asked again, if it isn't now.
    pub fn left(&mut self, question: &Failure, now: Instant) -> Option<Duration> {
        self.has(question, now)
            .then(|| self.until[&question.into()].duration_since(now))
    }

    /// Keeps the question unasked; how long for.
    pub fn keep(&mut self, question: &Failure, asked: Asked, now: Instant) -> Duration {
        let wait = asked.wait();
        self.until.insert(question.into(), now + wait);
        wait
    }

    pub fn clear(&mut self) {
        self.until.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn question(name: &str) -> Failure {
        let answer = crate::dns::tests::response(name, &["203.0.113.7".parse().unwrap()]);
        crate::dns::public_answer(&answer).expect("an answer").0
    }

    #[test]
    fn a_no_is_kept_for_minutes_and_silence_for_seconds() {
        let mut unasked = Unasked::default();
        let (typo, db) = (question("typo.example.cloud"), question("db.example.cloud"));
        let start = Instant::now();
        assert!(!unasked.has(&typo, start));
        unasked.keep(&typo, Asked::AllAnswered, start);
        unasked.keep(&db, Asked::OneDidnt, start);
        assert!(unasked.has(&typo, start) && unasked.has(&db, start));
        let soon = start + UNANSWERED_FOR;
        assert!(unasked.has(&typo, soon), "every tunnel said no");
        assert!(!unasked.has(&db, soon), "a tunnel may know it");
        assert!(!unasked.has(&typo, start + UNKNOWN_FOR));
        unasked.keep(&typo, Asked::AllAnswered, start);
        unasked.clear();
        assert!(!unasked.has(&typo, start));
    }

    /// A colleague's internal service, 2026-12-08: its private address
    /// once didn't answer through the tunnel, and its public answer stood
    /// for 5 minutes as if there were no split.
    #[test]
    fn an_address_silent_through_the_tunnel_is_checked_again_within_a_minute() {
        let mut unasked = Unasked::default();
        let ea = question("ea.intranet.acme.example");
        let start = Instant::now();
        let wait = unasked.keep(&ea, Asked::AllAnswered.and(Asked::Unreached), start);
        assert_eq!(wait, Duration::from_secs(60));
        assert_eq!(unasked.left(&ea, start), Some(wait));
        assert_eq!(
            unasked.left(&ea, start + Duration::from_secs(45)),
            Some(Duration::from_secs(15))
        );
        assert_eq!(unasked.left(&ea, start + wait), None);
        // A DNS that didn't answer at all is asked again sooner still.
        assert_eq!(
            Asked::Unreached.and(Asked::OneDidnt),
            Asked::OneDidnt.and(Asked::Unreached)
        );
        assert_eq!(Asked::Unreached.and(Asked::OneDidnt).wait(), UNANSWERED_FOR);
    }
}
