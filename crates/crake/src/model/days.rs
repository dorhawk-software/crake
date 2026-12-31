//! The log by day: what's shown, its rows, and today's summary, events and
//! traffic.

use super::outage::{Dotted, Shown};
use super::*;

pub struct Minute<T> {
    pub time: jiff::civil::Time,
    pub value: T,
}

impl<T> Minute<T> {
    pub fn position(&self) -> f32 {
        self.time.hour() as f32 * crate::units::MINUTES_PER_HOUR_F + self.time.minute() as f32
    }
}

impl Show {
    pub const ALL: [Show; 5] = [
        Show::Everything,
        Show::Routed,
        Show::LeftAlone,
        Show::Undone,
        Show::Tunnels,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Show::Everything => "Everything",
            Show::Routed => "Routed",
            Show::LeftAlone => "Left alone",
            Show::Undone => "Undone",
            Show::Tunnels => "Tunnels",
        }
    }

    pub(super) fn keeps(self, kind: LogKind) -> bool {
        match self {
            Show::Everything => true,
            Show::Routed => kind == LogKind::Routed,
            Show::LeftAlone => kind == LogKind::LeftAlone,
            Show::Undone => kind == LogKind::Undone,
            Show::Tunnels => kind == LogKind::System,
        }
    }
}

impl Model {
    pub fn display_of(&self, tunnel: Option<&str>) -> String {
        let Some(t) = tunnel else {
            return "System".into();
        };
        self.tunnels
            .iter()
            .find(|x| x.name == t)
            .map(|x| x.display.clone())
            .unwrap_or_else(|| t.to_owned())
    }

    /// The log by day, newest first, filtered: by kind, by tunnel (its
    /// name), by search words (in the sentence, its reason, the addresses,
    /// the tunnel).
    pub fn log_days(&self, show: Show, tunnel: Option<&str>, search: &str) -> Vec<Day> {
        let tz = jiff::tz::TimeZone::system();
        let today = jiff::ZonedDateTime::now().date();
        let words: Vec<String> = search.split_whitespace().map(str::to_lowercase).collect();
        let mut days: Vec<(jiff::civil::Date, Day)> = Vec::new();
        let mut shown: Vec<Shown> = Vec::new();
        let notices: Vec<String> = self.waiting().into_iter().map(|w| w.key).collect();
        for (index, e) in self.log.iter().enumerate().rev() {
            if !show.keeps(e.kind) || tunnel.is_some_and(|t| e.tunnel.as_deref() != Some(t)) {
                continue;
            }
            let Ok(ts) = e.ts.parse::<jiff::Timestamp>() else {
                continue;
            };
            let at = ts.to_zoned_datetime(tz.clone());
            let badge = match e.kind {
                // A tunnel's own event names the tunnel; the dot on the
                // line already says it was an event (until 2026-11-30 a
                // "System" chip, so the column meant two things).
                LogKind::System if e.tunnel.is_none() => "\u{2014}".to_owned(),
                _ => self.display_of(e.tunnel.as_deref()),
            };
            let why = e.reason.clone().unwrap_or_default();
            let time = at.strftime("%H:%M").to_string();
            let haystack = format!(
                "{time} {} {} {} {} {}",
                e.message,
                why,
                e.hosts.join(" "),
                badge,
                self.display_of(e.tunnel.as_deref())
            )
            .to_lowercase();
            if !words.iter().all(|w| haystack.contains(w)) {
                continue;
            }
            let row = Row {
                at: ts,
                time,
                index,
                attempts: Vec::new(),
                kind: e.kind,
                text: e.message.clone(),
                why,
                badge,
                show_in: match (e.kind, e.tunnel.as_ref(), e.hosts.first()) {
                    (LogKind::Routed, Some(t), Some(h)) => Some((t.clone(), h.clone())),
                    _ => None,
                },
                question: self.row_question(e, &notices),
                race: e.race,
                dotted: Dotted::default(),
                machine: super::machine::of_tunnel(&self.tunnels, e.tunnel.as_deref()),
            };
            shown.push(Shown { at: ts, entry: e });
            let date = at.date();
            match days.last_mut() {
                Some((d, day)) if *d == date => day.rows.push(row),
                _ => {
                    let title = if date == today {
                        "Today".to_owned()
                    } else if today.yesterday().ok() == Some(date) {
                        "Yesterday".to_owned()
                    } else {
                        date.strftime("%A %-d %B").to_string()
                    };
                    days.push((
                        date,
                        Day {
                            title,
                            rows: vec![row],
                        },
                    ));
                }
            }
        }
        let rows = days.iter_mut().flat_map(|(_, day)| &mut day.rows);
        for (row, dotted) in rows.zip(super::outage::dotted(&shown)) {
            row.dotted = dotted;
        }
        days.into_iter().map(|(_, d)| d).collect()
    }

    /// The day's routed and left-alone decisions: (minutes since midnight, entry),
    /// oldest first.
    pub fn day_events(&self, date: jiff::civil::Date) -> Vec<Minute<LogEntry>> {
        let tz = jiff::tz::TimeZone::system();
        self.log
            .iter()
            .filter(|e| matches!(e.kind, LogKind::Routed | LogKind::LeftAlone))
            .filter_map(|e| {
                let at =
                    e.ts.parse::<jiff::Timestamp>()
                        .ok()?
                        .to_zoned_datetime(tz.clone());
                (at.date() == date).then(|| Minute {
                    time: at.time(),
                    value: e.clone(),
                })
            })
            .collect()
    }

    /// Use the same local clock as the decision marks, including on DST changes.
    pub fn day_traffic(&self, date: jiff::civil::Date) -> Vec<Minute<u64>> {
        let zone = jiff::tz::TimeZone::system();
        let mut traffic = std::collections::BTreeMap::new();
        for &(minute, bytes) in &self.days {
            let stamp =
                jiff::Timestamp::from_second((minute * crate::units::SECS_PER_MINUTE) as i64)
                    .expect("craked counts minutes of the clock");
            let at = stamp.to_zoned_datetime(zone.clone());
            if at.date() == date {
                *traffic.entry(at.time()).or_insert(0_u64) += bytes;
            }
        }
        traffic
            .into_iter()
            .map(|(time, value)| Minute { time, value })
            .collect()
    }
}

pub(super) fn local_time(ts: &str) -> String {
    ts.parse::<jiff::Timestamp>()
        .map(|t| {
            t.to_zoned_datetime(jiff::tz::TimeZone::system())
                .strftime("%H:%M")
                .to_string()
        })
        .unwrap_or_default()
}

/// What the log window shows (DESIGN.md: Log). One filter at a time per kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Show {
    #[default]
    Everything,
    Routed,
    LeftAlone,
    Undone,
    Tunnels,
}

/// One row of the log.
#[derive(Clone, Debug)]
pub struct Row {
    /// Position before filtering, so a hidden decision still separates attempts.
    pub index: usize,
    pub attempts: Vec<(jiff::Timestamp, String)>,
    pub at: jiff::Timestamp,
    /// "13:21", local time.
    pub time: String,
    pub kind: LogKind,
    pub text: String,
    pub why: String,
    /// The tunnel's name; "—" when it was left alone, "System" for system events.
    pub badge: String,
    /// A routed row's tunnel (its name) and host: "Show in ACME" opens
    /// tunnel detail there.
    pub show_in: Option<(String, String)>,
    /// A short name's question (its tags, its Use actions).
    pub question: Option<Question>,
    /// A routed row's race, drawn when it's opened.
    pub race: Option<crake_proto::line::Race>,
    /// Where the line beside it is dotted (a tunnel was lost).
    pub dotted: Dotted,
    /// Its tunnel's machine, for a tunnel through one: named in mono.
    pub machine: Option<crake_proto::link::Machine>,
}

/// A short name's question in the log (waiting-for-you.html): each
/// tunnel's tag, and its Use actions while it can still be answered.
#[derive(Clone, Debug, Default)]
pub struct Question {
    pub name: String,
    /// Each tunnel asked about, by its display name.
    pub tags: Vec<String>,
    /// (tunnel, its display name, its full name) for each Use, while it
    /// can still be answered.
    pub choices: Vec<(String, String, String)>,
    /// Shown as a notice now: its mark is amber (it needs you).
    pub waiting: bool,
}

impl Model {
    /// `e`'s question, when it asks about a short name; `notices`: the
    /// questions shown as notices now.
    fn row_question(&self, e: &LogEntry, notices: &[String]) -> Option<Question> {
        let short = e.short.as_ref().filter(|_| e.kind == LogKind::Asked)?;
        let choices = self.answerable(e).map_or_else(Vec::new, |w| {
            w.choices
                .into_iter()
                .map(|(t, full)| (t.clone(), self.display_of(Some(&t)), full))
                .collect()
        });
        Some(Question {
            name: short.name.clone(),
            tags: short
                .full
                .iter()
                .map(|(t, _)| self.display_of(Some(t)))
                .collect(),
            choices,
            waiting: notices.contains(&super::waiting::key(e)),
        })
    }
}

/// The log's rows for one day, newest first.
#[derive(Clone, Debug)]
pub struct Day {
    /// "Today", "Yesterday", or "Monday 7 October".
    pub title: String,
    pub rows: Vec<Row>,
}
