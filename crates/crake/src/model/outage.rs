//! Where the log's line is dotted: from where a tunnel's gateway was lost
//! to where it came back (DESIGN.md, "A tunnel lost is a dotted stretch").

use std::time::Duration;

use crake_proto::LogEntry;
use crake_proto::line::Outage;

/// Which part of a row's line is dotted: over its mark, under it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dotted {
    pub above: bool,
    pub below: bool,
}

/// A row and when it happened.
pub struct Shown<'a> {
    pub at: jiff::Timestamp,
    pub entry: &'a LogEntry,
}

/// How much earlier than its length says a stretch may start: the length
/// is in whole seconds, the entries' times are finer.
const SLACK: Duration = Duration::from_secs(2);

/// Each row's, for `rows` newest first. A stretch is drawn between its two
/// dots only: with one filtered away, the line is whole.
pub fn dotted(rows: &[Shown]) -> Vec<Dotted> {
    let mut out = vec![Dotted::default(); rows.len()];
    for (i, back) in rows.iter().enumerate() {
        let Some(between) = rows_to_the_loss(back, &rows[i + 1..]) else {
            continue;
        };
        let lost = i + between + 1;
        out[i].below = true;
        out[lost].above = true;
        for row in &mut out[i + 1..lost] {
            *row = Dotted {
                above: true,
                below: true,
            };
        }
    }
    out
}

/// When `back` is a tunnel that came back: how many of the `earlier` rows
/// are between it and the row where that tunnel was lost.
fn rows_to_the_loss(back: &Shown, earlier: &[Shown]) -> Option<usize> {
    let Some(Outage::Back { gone }) = back.entry.outage else {
        return None;
    };
    let while_gone = |row: &&Shown| {
        Duration::try_from(back.at.duration_since(row.at)).is_ok_and(|ago| ago <= gone + SLACK)
    };
    let lost = |row: &Shown| {
        row.entry.outage == Some(Outage::Lost) && row.entry.tunnel == back.entry.tunnel
    };
    earlier
        .iter()
        .take_while(while_gone)
        .enumerate()
        .filter(|(_, row)| lost(row))
        .map(|(i, _)| i)
        .last()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crake_proto::LogKind;
    use jiff::civil::{Time, time};

    fn acme(at: Time, outage: Option<Outage>) -> LogEntry {
        LogEntry {
            ts: at
                .on(2026, 10, 9)
                .in_tz("UTC")
                .unwrap()
                .timestamp()
                .to_string(),
            kind: LogKind::System,
            tunnel: Some("acme".into()),
            message: String::new(),
            reason: None,
            hosts: Vec::new(),
            others: Vec::new(),
            short: None,
            race: None,
            outage,
        }
    }

    fn nord(at: Time, outage: Option<Outage>) -> LogEntry {
        LogEntry {
            tunnel: Some("nord".into()),
            ..acme(at, outage)
        }
    }

    /// "." whole, "^" dotted above, "v" below, "|" both.
    fn drawn(rows: &[LogEntry]) -> String {
        let shown: Vec<_> = rows
            .iter()
            .map(|entry| Shown {
                at: entry.ts.parse().unwrap(),
                entry,
            })
            .collect();
        dotted(&shown)
            .into_iter()
            .map(|d| match (d.above, d.below) {
                (false, false) => '.',
                (true, false) => '^',
                (false, true) => 'v',
                (true, true) => '|',
            })
            .collect()
    }

    const BACK: Option<Outage> = Some(Outage::Back {
        gone: Duration::from_secs(42),
    });
    const LOST: Option<Outage> = Some(Outage::Lost);

    #[test]
    fn a_lost_tunnel_is_dotted_until_it_is_back() {
        let rows = [
            acme(time(12, 45, 0, 0), None),
            acme(time(12, 41, 22, 0), BACK),
            nord(time(12, 41, 0, 0), None),
            acme(time(12, 40, 40, 0), LOST),
            acme(time(12, 30, 0, 0), None),
        ];
        assert_eq!(drawn(&rows), ".v|^.");
    }

    #[test]
    fn a_stretch_needs_both_its_dots() {
        assert_eq!(drawn(&[acme(time(12, 41, 22, 0), BACK)]), ".");
        assert_eq!(drawn(&[acme(time(12, 40, 40, 0), LOST)]), ".");
        // Another tunnel's, and one switched off and on since (an older loss).
        let other = [
            acme(time(12, 41, 22, 0), BACK),
            nord(time(12, 40, 40, 0), LOST),
            acme(time(9, 0, 0, 0), LOST),
        ];
        assert_eq!(drawn(&other), "...");
    }

    #[test]
    fn a_loss_said_twice_starts_at_the_first() {
        let rows = [
            acme(time(12, 41, 22, 0), BACK),
            acme(time(12, 41, 0, 0), LOST),
            acme(time(12, 40, 40, 0), LOST),
        ];
        assert_eq!(drawn(&rows), "v|^");
    }
}
