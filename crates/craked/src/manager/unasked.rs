//! Questions the tunnels' DNS isn't asked again for a while: what each of
//! them said no to, and, much shorter, what one didn't answer.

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

/// How asking the tunnels about a name went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Asked {
    AllAnswered,
    OneDidnt,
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

    pub fn keep(&mut self, question: &Failure, asked: Asked, now: Instant) {
        let wait = match asked {
            Asked::AllAnswered => UNKNOWN_FOR,
            Asked::OneDidnt => UNANSWERED_FOR,
        };
        self.until.insert(question.into(), now + wait);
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
}
