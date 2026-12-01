//! The detail under the graph, in two tabs: "Right now" (the open
//! connections, busiest first) and "Where things go" (every rule Crake
//! has: learned, pinned, sent direct with Undo, never, and everything
//! else).

use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::{Div, FontWeight, div, px, svg};

use crate::model::{Model, RowKind};
use crate::theme::{Theme, fonts};

use super::graph::rate;

/// The most rows a tab lists (the rest are counted under them).
pub const MOST_ROWS: usize = 100;
/// The way that is no tunnel.
const DIRECT: &str = "direct";
const MINUTE: u64 = 60;
/// Column widths: the way, a column of words, a column of numbers.
const WAY_COL: f32 = 150.;
const WHY_COL: f32 = 340.;
const NUMBER_COL: f32 = 90.;
const HOUR: u64 = 60 * MINUTE;
/// A destination's name in a row (px).
const DEST_SIZE: f32 = 13.;
/// The way's mark: the tick's column, empty where nothing was decided.
const TICK_W: f32 = 14.;

/// A row: destination (and the address under a name), the way, and the
/// two right-hand columns.
pub struct Row {
    pub dest: String,
    pub under: Option<String>,
    pub goes: String,
    /// Crake learned the host for this way: the tick.
    pub learned: bool,
    /// The way is a tunnel that isn't connected: greyed, since the
    /// host goes direct until it is.
    pub off: bool,
    pub cols: Vec<String>,
}

/// "Right now": each open connection, busiest first, with the rate it's
/// ordered by: over the last twenty seconds or so, so rows don't trade
/// places every second and a row never shows more than the one above it
/// (critique 2026-10-15: 313 KB/s stood above 380).
pub fn right_now(model: &Model, now: Instant) -> Vec<Row> {
    let Some(rates) = model.live.rates.as_ref() else {
        return Vec::new();
    };
    let mut conns: Vec<_> = rates.connections.iter().collect();
    conns.sort_by(|a, b| {
        model
            .live
            .standing(&b.0)
            .total_cmp(&model.live.standing(&a.0))
            .then_with(|| a.0.key().cmp(&b.0.key()))
    });
    let mut learned: std::collections::HashMap<Option<String>, std::collections::HashSet<String>> =
        std::collections::HashMap::new();
    conns
        .into_iter()
        .map(|(c, _)| Row {
            dest: format!(
                "{}:{}",
                c.name.clone().unwrap_or_else(|| c.dst.to_string()),
                c.dport
            ),
            under: None,
            goes: way_label(model, c.tunnel.as_deref()),
            learned: learned
                .entry(c.tunnel.clone())
                .or_insert_with(|| super::graph::learned_labels(model, c.tunnel.as_deref()))
                .contains(&c.name.clone().unwrap_or_else(|| c.dst.to_string())),
            off: false,
            cols: vec![
                rate(model.live.standing(c)),
                model.live.open_for(c, now).map(since).unwrap_or_default(),
            ],
        })
        .collect()
}

/// "Where things go": what each tunnel sends (learned, pinned), what was
/// sent direct with Undo, the never list, and everything else.
pub fn where_things_go(model: &Model) -> Vec<Row> {
    let mut rows = Vec::new();
    for tunnel in &model.tunnels {
        // Only a connected tunnel carries its hosts (craked's `owner_of`).
        let off = tunnel.state != "connected";
        for r in model.host_rows.get(&tunnel.name).into_iter().flatten() {
            let (way, why) = match r.kind {
                RowKind::Direct => (None, "You sent it direct with Undo".to_owned()),
                RowKind::Pinned => (Some(tunnel.name.clone()), "Pinned".to_owned()),
                RowKind::Added => (
                    Some(tunnel.name.clone()),
                    crate::tunnel_detail::added_how(r),
                ),
                RowKind::Learned | RowKind::Short => (
                    Some(tunnel.name.clone()),
                    crate::tunnel_detail::learned_how(r),
                ),
            };
            let learned = matches!(r.kind, RowKind::Learned | RowKind::Short);
            let off = off && way.is_some();
            let why = if off {
                let is = if tunnel.state == "off" {
                    "is off"
                } else {
                    "isn\u{2019}t connected"
                };
                format!("{} {is}: direct for now \u{b7} {why}", tunnel.display)
            } else {
                why
            };
            rows.push(Row {
                dest: r.name.clone().unwrap_or_else(|| r.target.clone()),
                under: r.name.as_ref().map(|_| r.target.clone()),
                goes: match &way {
                    Some(_) => format!("through {}", tunnel.display),
                    None => DIRECT.into(),
                },
                learned,
                off,
                cols: vec![why],
            });
        }
    }
    for never in model.setting_list("never") {
        rows.push(Row {
            dest: never,
            under: None,
            goes: DIRECT.into(),
            learned: false,
            off: false,
            cols: vec!["Never through a tunnel (Settings \u{2192} Learning)".into()],
        });
    }
    let full = model
        .tunnels
        .iter()
        .find(|t| t.full_tunnel && t.state == "connected");
    rows.push(Row {
        dest: "Everything else".into(),
        under: None,
        goes: full.map_or(DIRECT.into(), |t| format!("through {}", t.display)),
        learned: false,
        off: false,
        cols: vec![match full {
            Some(t) => format!("{} is a full tunnel", t.display),
            None => "Crake sends a host through a tunnel only when it needs one".into(),
        }],
    });
    rows
}

/// A way's name in a row: the tunnel's, or "direct".
fn way_label(model: &Model, tunnel: Option<&str>) -> String {
    match tunnel {
        Some(name) => model
            .tunnels
            .iter()
            .find(|t| t.name == name)
            .map_or_else(|| name.to_owned(), |t| t.display.clone()),
        None => DIRECT.into(),
    }
}

/// How long a connection has been open: "12 s", "4 min", "1 h".
pub fn since(d: Duration) -> String {
    let s = d.as_secs();
    if s < MINUTE {
        format!("{s} s")
    } else if s < HOUR {
        format!("{} min", s / MINUTE)
    } else {
        format!("{} h", s / HOUR)
    }
}

/// The table: a header line, then the rows (up to MOST_ROWS, then how
/// many more).
pub fn table(heads: &[&'static str], rows: &[Row], t: &Theme, cx: &gpui_kit::App) -> Div {
    let cell = |w: f32| div().w(px(w)).flex_none().min_w_0();
    let right_cols = heads.len().saturating_sub(2);
    let head = heads.iter().enumerate().fold(
        div()
            .flex()
            .py(px(9.))
            .text_size(px(13.))
            .line_height(px(17.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(t.muted),
        |row, (i, h)| match i {
            0 => row.child(div().flex_1().min_w_0().child(*h)),
            1 => row.child(cell(WAY_COL).child(*h)),
            _ => row.child(
                right(
                    cell(if right_cols == 1 { WHY_COL } else { NUMBER_COL }),
                    right_cols,
                )
                .child(*h),
            ),
        },
    );
    let mut body = div().flex().flex_col().child(head);
    for (i, r) in rows.iter().take(MOST_ROWS).enumerate() {
        let mut line = div()
            .flex()
            .items_center()
            .py(px(10.))
            .border_t_1()
            .border_color(t.line)
            .text_size(px(13.))
            .line_height(px(17.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(crate::full_name::host_name(
                        ("dest", i),
                        r.dest.clone(),
                        DEST_SIZE,
                        t,
                        cx,
                    ))
                    .when_some(r.under.clone(), |d, under| {
                        d.child(div().text_size(px(12.)).text_color(t.muted).child(under))
                    }),
            )
            .child(cell(WAY_COL).child(way(&r.goes, r.learned, r.off, t)));
        for c in &r.cols {
            line = line.child(
                right(
                    cell(if right_cols == 1 { WHY_COL } else { NUMBER_COL }),
                    right_cols,
                )
                .text_color(t.muted)
                .when(right_cols > 1, |d| d.font_family(fonts::MONO))
                .child(c.clone()),
            );
        }
        body = body.child(line);
    }
    if rows.len() > MOST_ROWS {
        body = body.child(
            div()
                .py(px(7.))
                .text_size(px(13.))
                .text_color(t.muted)
                .child(format!("and {} more", rows.len() - MOST_ROWS)),
        );
    }
    body
}

/// Numbers sit right; a single wide column of words stays left.
fn right(d: Div, right_cols: usize) -> Div {
    if right_cols > 1 {
        d.flex().justify_end()
    } else {
        d.pl(px(10.))
    }
}

/// A way: its name, after the two-stroke tick when Crake learned the host
/// for it (a decision); a direct row has no mark and is muted, as is a
/// tunnel that's off.
fn way(label: &str, learned: bool, off: bool, t: &Theme) -> Div {
    let quiet = off || label == DIRECT;
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .when(quiet, |d| d.text_color(t.muted))
        .when(!quiet, |d| d.font_weight(FontWeight::SEMIBOLD))
        .child(
            div()
                .size(px(TICK_W))
                .flex_none()
                .when(learned && !off, |d| {
                    d.child(
                        svg()
                            .path("crake/mark-routed.svg")
                            .size(px(TICK_W))
                            .text_color(t.accent),
                    )
                }),
        )
        .child(label.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_long_in_words() {
        assert_eq!(since(Duration::from_secs(12)), "12 s");
        assert_eq!(since(Duration::from_secs(4 * 60 + 5)), "4 min");
        assert_eq!(since(Duration::from_secs(3 * 3600)), "3 h");
    }

    #[test]
    fn every_rule_and_then_everything_else() {
        let mut m = crate::model::demo();
        m.host_rows.insert(
            "acme".into(),
            vec![
                crate::model::HostRow {
                    target: "10.40.1.10".into(),
                    name: Some("git.acme.internal".into()),
                    kind: RowKind::Learned,
                    learned: Some((0, "probe".into())),
                    addresses: None,
                    used_ago: None,
                },
                crate::model::HostRow {
                    target: "10.40.8.0/24".into(),
                    kind: RowKind::Pinned,
                    ..Default::default()
                },
                crate::model::HostRow {
                    target: "10.40.1.11".into(),
                    kind: RowKind::Direct,
                    ..Default::default()
                },
            ],
        );
        m.settings.insert("never".into(), "192.168.0.0/16".into());
        let rows = where_things_go(&m);
        let acme = &m.tunnels.iter().find(|t| t.name == "acme").unwrap().display;
        assert_eq!(rows[0].dest, "git.acme.internal");
        assert_eq!(rows[0].under.as_deref(), Some("10.40.1.10"));
        assert_eq!(rows[0].goes, format!("through {acme}"));
        assert_eq!(rows[1].cols, ["Pinned"]);
        assert_eq!(rows[2].goes, "direct");
        assert!(
            rows.iter()
                .any(|r| r.dest == "192.168.0.0/16" && r.goes == "direct")
        );
        let last = rows.last().unwrap();
        assert_eq!(last.dest, "Everything else");
        assert!(!rows[0].off, "ACME is connected");
    }

    /// A tunnel that's off still lists what it learned, greyed: those hosts
    /// go direct until it's on (the user, 2026-10-28: a public site
    /// "through" a tunnel that had been off for two days).
    #[test]
    fn a_tunnel_thats_off_sends_its_hosts_direct_for_now() {
        let mut m = crate::model::demo();
        let acme = m.tunnels.iter_mut().find(|t| t.name == "acme").unwrap();
        acme.state = "off".into();
        let display = acme.display.clone();
        m.host_rows.insert(
            "acme".into(),
            vec![
                crate::model::HostRow {
                    target: "203.0.113.20".into(),
                    name: Some("www.globex.example".into()),
                    kind: RowKind::Learned,
                    learned: Some((0, "probe".into())),
                    addresses: None,
                    used_ago: None,
                },
                crate::model::HostRow {
                    target: "203.0.113.21".into(),
                    kind: RowKind::Direct,
                    ..Default::default()
                },
            ],
        );
        let rows = where_things_go(&m);
        assert_eq!(rows[0].goes, format!("through {display}"));
        assert!(rows[0].off);
        assert!(
            rows[0].cols[0].starts_with(&format!("{display} is off: direct for now \u{b7} ")),
            "{}",
            rows[0].cols[0]
        );
        assert!(!rows[1].off, "sent direct with Undo: direct either way");
        m.tunnels
            .iter_mut()
            .find(|t| t.name == "acme")
            .unwrap()
            .state = "connecting".into();
        let rows = where_things_go(&m);
        assert!(rows[0].cols[0].starts_with(&format!("{display} isn\u{2019}t connected: ")));
    }
}
