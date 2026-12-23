//! Group nearby decisions on the time axis, keeping each timestamp for log navigation.

use super::*;

pub(super) struct Group<'a> {
    pub(super) latest: jiff::Timestamp,
    pub(super) routed: bool,
    pub(super) entries: Vec<standing::Decision<'a>>,
    pub(super) times: Vec<jiff::Timestamp>,
}

impl Group<'_> {
    pub(super) fn mark(self, now: jiff::Timestamp) -> Mark {
        let Group {
            latest,
            routed,
            entries,
            times,
        } = self;
        let standing: Vec<&LogEntry> = entries
            .iter()
            .filter(|(_, s)| *s)
            .map(|(e, _)| *e)
            .collect();
        let all: Vec<&LogEntry> = entries.iter().map(|(e, _)| *e).collect();
        // The latest of them, undone or not: undo and redo don't
        // make the tick grow in again.
        let last = all.last().expect("a group starts with one decision");
        Mark {
            entries: times,
            ago: (now.as_second() - latest.as_second()) as f32 / crate::units::SECS_PER_MINUTE_F,
            routed,
            count: if standing.is_empty() {
                all.len()
            } else {
                standing.len()
            },
            undone: standing.is_empty(),
            ts: last.ts.clone(),
            time: local_time(&last.ts),
            text: mark_text(if standing.is_empty() { &all } else { &standing }),
        }
    }
}
