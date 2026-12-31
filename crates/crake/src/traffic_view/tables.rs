//! The detail under the graph, in two tabs: "Right now" (the open
//! connections: `now`) and "Where things go" (every rule Crake has:
//! learned, pinned, sent direct with Undo, never, and everything else),
//! and what their tables share.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{Div, FontWeight, Rgba, div, px, svg};

use crate::client::Tunnel;
use crate::model::{Model, RowKind};
use crate::theme::Theme;

/// The most rows a tab lists (the rest are counted under them).
pub const MOST_ROWS: usize = 100;
/// The way that is no tunnel.
const DIRECT: &str = "direct";
const MINUTE: u64 = 60;
/// Column widths: the way, a column of words, a column of numbers.
pub(super) const WAY_COL: f32 = 150.;
const WHY_COL: f32 = 340.;
pub(super) const NUMBER_COL: f32 = 90.;
const HOUR: u64 = 60 * MINUTE;
/// A destination's name in a row (px).
pub(super) const DEST_SIZE: f32 = 13.;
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

/// Why a tunnel that isn't connected doesn't carry a host now, before why
/// it would: direct for now; or, through another machine whose VPN is down
/// or which stopped, not reached until it's back, never sent around it
/// (design/proposals/through-a-machine.html, 2).
fn not_carried(
    tunnel: &crate::client::Tunnel,
    // practices-allow types: the row's reason, as tunnel detail words it
    why: &str,
) -> String {
    use crate::model::machine::{Waits, machine, waits};
    let display = &tunnel.display;
    let back = "not reached until it\u{2019}s back";
    match (waits(tunnel), machine(tunnel)) {
        (Some(Waits::VpnDown), _) => format!("{display}\u{2019}s VPN is down: {back} \u{b7} {why}"),
        (Some(Waits::Stopped | Waits::Starting), Some(m)) => {
            format!("{} isn\u{2019}t running: {back} \u{b7} {why}", m.0)
        }
        // practices-allow types: craked's word for the state, as client.rs keeps it
        _ if tunnel.state == "off" => format!("{display} is off: direct for now \u{b7} {why}"),
        _ => format!("{display} isn\u{2019}t connected: direct for now \u{b7} {why}"),
    }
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
            let why = if off { not_carried(tunnel, &why) } else { why };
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
pub(super) fn way_label(tunnels: &[Tunnel], tunnel_name: Option<&str>) -> String {
    let Some(name) = tunnel_name else {
        return DIRECT.into();
    };
    tunnels
        .iter()
        .find(|t| t.name == name)
        .map_or_else(|| name.to_owned(), |t| t.display.clone())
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

/// A cell `width` wide.
pub(super) fn cell(width: f32) -> Div {
    div().w(px(width)).flex_none().min_w_0()
}

/// What a table has after the destination and the way.
#[derive(Clone, Copy)]
pub(super) enum Columns {
    NowSince,
    Why,
}

/// The header line.
pub(super) fn head(columns: Columns, muted: Rgba) -> Div {
    let line = div()
        .flex()
        .py(px(9.))
        .text_size(px(DEST_SIZE))
        .line_height(px(17.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(muted)
        .child(div().flex_1().min_w_0().child("Destination"))
        .child(cell(WAY_COL).child("Way"));
    let number = |head_text: &'static str| cell(NUMBER_COL).flex().justify_end().child(head_text);
    match columns {
        Columns::NowSince => line.child(number("Now")).child(number("Since")),
        Columns::Why => line.child(why_cell().child("Why")),
    }
}

/// Numbers sit right; the one wide column of words stays left.
fn why_cell() -> Div {
    cell(WHY_COL).pl(px(10.))
}

/// "and 12 more", past the rows a table lists.
pub(super) fn and_more(rows: usize, muted: Rgba) -> Option<Div> {
    (rows > MOST_ROWS).then(|| {
        div()
            .py(px(7.))
            .text_size(px(DEST_SIZE))
            .text_color(muted)
            .child(format!("and {} more", rows - MOST_ROWS))
    })
}

/// "Where things go": its header line, then the rows.
pub fn table(rows: &[Row], t: &Theme, cx: &gpui_kit::App) -> Div {
    let mut body = div().flex().flex_col().child(head(Columns::Why, t.muted));
    for (i, r) in rows.iter().take(MOST_ROWS).enumerate() {
        body = body.child(row_line(i, r, t, cx));
    }
    body.children(and_more(rows.len(), t.muted))
}

fn row_line(i: usize, r: &Row, t: &Theme, cx: &gpui_kit::App) -> Div {
    let Row { learned, off, .. } = *r;
    let label = &r.goes;
    let name = crate::full_name::host_name(("dest", i), r.dest.clone(), DEST_SIZE, t, cx);
    let under = r
        .under
        .clone()
        .map(|under| div().text_size(px(12.)).text_color(t.muted).child(under));
    div()
        .flex()
        .items_center()
        .py(px(10.))
        .border_t_1()
        .border_color(t.line)
        .text_size(px(DEST_SIZE))
        .line_height(px(17.))
        .child(div().flex_1().min_w_0().child(name).children(under))
        .child(cell(WAY_COL).child(way(
            Way {
                label,
                learned,
                off,
            },
            t,
        )))
        .children(
            r.cols
                .iter()
                .map(|c| why_cell().text_color(t.muted).child(c.clone())),
        )
}

/// A way, as a row says it.
pub(super) struct Way<'a> {
    pub label: &'a str,
    /// Crake learned the host for it.
    pub learned: bool,
    /// A tunnel that isn't connected.
    pub off: bool,
}

/// A way: its name, after the two-stroke tick when Crake learned the host
/// for it (a decision); a direct row has no mark and is muted, as is a
/// tunnel that's off.
pub(super) fn way(way: Way<'_>, t: &Theme) -> Div {
    let Way {
        label,
        learned,
        off,
    } = way;
    let quiet = off || label == DIRECT;
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        // practices-allow pop: a live table, its rows read anew each second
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
                    also: Vec::new(),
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
                    also: Vec::new(),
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
        // Through a container whose VPN went down, or which stopped: the
        // host waits for it, never direct (through-a-machine.html, 2).
        let acme = the_sample_s_acme(&mut m.tunnels);
        acme.protocol = "link".into();
        acme.gateway = "container:acme-vpn".into();
        acme.since = 1;
        let rows = where_things_go(&m);
        assert!(
            rows[0].cols[0].starts_with(&format!(
                "{display}\u{2019}s VPN is down: not reached until it\u{2019}s back \u{b7} "
            )),
            "{}",
            rows[0].cols[0]
        );
        let acme = the_sample_s_acme(&mut m.tunnels);
        acme.machine = crate::model::machine::Running::Stopped;
        let rows = where_things_go(&m);
        let machine = "acme-vpn";
        assert!(rows[0].cols[0].starts_with(&format!(
            "{machine} isn\u{2019}t running: not reached until it\u{2019}s back \u{b7} "
        )));
    }

    /// The sample's ACME, to change.
    fn the_sample_s_acme(tunnels: &mut [crate::client::Tunnel]) -> &mut crate::client::Tunnel {
        // practices-allow types: the sample's own tunnel, by its name
        tunnels.iter_mut().find(|t| t.name == "acme").unwrap()
    }
}
