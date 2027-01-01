//! "Right now": the open connections, one row for a destination and its
//! way, with how many there are and, behind an arrow, its addresses
//! (design/proposals/pointing-and-grouping.html, B).

use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};

use crate::motion::HoverExt as _;
use crake_proto::live::Connection;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Rgba, TestSupportExt, div, px};

use super::Traffic;
use super::graph::rate;
use super::tables::{self, Columns, DEST_SIZE, MOST_ROWS, NUMBER_COL, WAY_COL, Way};
use crate::focus::Keys as _;
use crate::model::{HostRow, Model};
use crate::theme::Theme;
use crate::theme::fonts;

/// What its rows are: a host and port, and the tunnel it goes through
/// (none: direct). TCP and UDP to one are one row.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Destination {
    host: Host,
    pub(super) port: u16,
    pub(super) tunnel_name: Option<String>,
}

/// A host, by the name it was looked up by, else by its address.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Host {
    Named(String),
    Address(IpAddr),
}

impl Destination {
    fn of(c: &Connection) -> Self {
        Self {
            host: c.name.clone().map_or(Host::Address(c.dst), Host::Named),
            port: c.dport,
            tunnel_name: c.tunnel.clone(),
        }
    }

    pub(super) fn host(&self) -> String {
        match &self.host {
            Host::Named(name) => name.clone(),
            Host::Address(address) => address.to_string(),
        }
    }

    /// Crake learned it for this way: one of the tunnel's hosts says so, by
    /// its name or by one of its addresses (one address can go by several
    /// names, and Crake learned it under one of them).
    fn learned(&self, hosts: &[HostRow], addresses: &[At]) -> bool {
        let host = self.host();
        let at = |r: &HostRow| addresses.iter().any(|a| r.target == a.address.to_string());
        hosts.iter().any(|r| {
            r.crakes_decision() && (r.target == host || r.name.as_ref() == Some(&host) || at(r))
        })
    }

    #[cfg(test)]
    pub fn is_direct(&self) -> bool {
        self.tunnel_name.is_none()
    }

    /// As "Check a host" takes it: with its port where it isn't the usual.
    pub(super) fn to_check(&self) -> String {
        match &self.host {
            _ if self.port == crake_proto::check::USUAL_PORT => self.host(),
            Host::Address(address) => std::net::SocketAddr::new(*address, self.port).to_string(),
            Host::Named(name) => format!("{name}:{}", self.port),
        }
    }

    /// "git.acme.internal:443".
    pub fn label(&self) -> String {
        format!("{}:{}", self.host(), self.port)
    }
}

/// Connections counted together: how many, their speed (bytes a second)
/// over the last few seconds, as shown, and over the last twenty or so,
/// which rows are ordered by, and how long the longest has been open.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tally {
    pub tcp: bool,
    pub udp: bool,
    pub connections: usize,
    pub speed_bytes: f64,
    pub standing_bytes: f64,
    pub open: Duration,
}

impl Tally {
    /// This one and `other` counted together.
    fn and(self, other: Self) -> Self {
        Self {
            tcp: self.tcp || other.tcp,
            udp: self.udp || other.udp,
            connections: self.connections + other.connections,
            speed_bytes: self.speed_bytes + other.speed_bytes,
            standing_bytes: self.standing_bytes + other.standing_bytes,
            open: self.open.max(other.open),
        }
    }

    /// "7 connections".
    fn count(&self) -> String {
        match self.connections {
            1 => "1 connection".to_owned(),
            n => format!("{n} connections"),
        }
    }
}

/// One of a destination's addresses.
pub struct At {
    pub address: IpAddr,
    pub tally: Tally,
}

/// A row: its total, and each of its addresses, the busiest first.
pub struct Row {
    pub to: Destination,
    pub total: Tally,
    pub addresses: Vec<At>,
    pub way_label: String,
    /// Crake learned the host for this way: the tick.
    pub learned: bool,
}

impl Row {
    /// An arrow opens its addresses, where there are several.
    fn unfolds(&self) -> bool {
        self.addresses.len() > 1
    }

    /// "2 connections", and what the arrow opens: "3 connections · 2
    /// addresses" (the user, 2026-12-01: why three had one and two hadn't).
    fn count(&self) -> String {
        let connections = self.total.count();
        if self.unfolds() {
            format!("{connections} \u{b7} {} addresses", self.addresses.len())
        } else {
            connections
        }
    }
}

/// The busiest first, by the speed over the last twenty seconds or so, so
/// rows don't trade places every second (critique 2026-10-15); each shows
/// its speed over the last few seconds, as "Now" and the graph's boxes do
/// (the user, 2026-12-06). Until then a row showed the twenty seconds it's
/// ordered by, so it never showed more than the one above it, but a burst
/// a while ago could show far more than the way's box.
pub fn right_now(model: &Model, now: Instant) -> Vec<Row> {
    let Some(rates) = model.live.rates.as_ref() else {
        return Vec::new();
    };
    let mut tallies: HashMap<Destination, HashMap<IpAddr, Tally>> = HashMap::new();
    for (c, shown_bytes) in &rates.connections {
        let one = Tally {
            tcp: !c.udp,
            udp: c.udp,
            connections: 1,
            speed_bytes: *shown_bytes,
            standing_bytes: model.live.standing(c),
            open: model.live.open_for(c, now),
        };
        let tally = tallies
            .entry(Destination::of(c))
            .or_default()
            .entry(c.dst)
            .or_default();
        *tally = tally.and(one);
    }
    let hosts = |to: &Destination| {
        let tunnel = to.tunnel_name.as_ref()?;
        model.host_rows.get(tunnel).map(Vec::as_slice)
    };
    let mut rows: Vec<Row> = tallies
        .into_iter()
        .map(|(to, by_address)| {
            let addresses = busiest_first(by_address);
            Row {
                total: addresses
                    .iter()
                    .fold(Tally::default(), |sum, at| sum.and(at.tally)),
                way_label: tables::way_label(&model.tunnels, to.tunnel_name.as_deref()),
                learned: to.learned(hosts(&to).unwrap_or_default(), &addresses),
                addresses,
                to,
            }
        })
        .collect();
    rows.sort_by(|a, b| {
        b.total
            .standing_bytes
            .total_cmp(&a.total.standing_bytes)
            .then_with(|| a.to.cmp(&b.to))
    });
    rows
}

fn busiest_first(by_address: HashMap<IpAddr, Tally>) -> Vec<At> {
    let mut addresses: Vec<At> = by_address
        .into_iter()
        .map(|(address, tally)| At { address, tally })
        .collect();
    addresses.sort_by(|a, b| {
        b.tally
            .standing_bytes
            .total_cmp(&a.tally.standing_bytes)
            .then(a.address.cmp(&b.address))
    });
    addresses
}

impl Traffic {
    pub(super) fn now_table(&self, rows: &[Row], t: &Theme, cx: &mut Context<Self>) -> Div {
        let mut body = div()
            .flex()
            .flex_col()
            .child(tables::head(Columns::NowSince, t.muted));
        for (i, row) in rows.iter().take(MOST_ROWS).enumerate() {
            body = body.child(self.now_row(i, row, t, cx));
        }
        body.children(tables::and_more(rows.len(), t.muted))
    }

    fn now_row(&self, i: usize, row: &Row, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.unfolded.contains(&row.to);
        let way = Way {
            label: &row.way_label,
            learned: row.learned,
            off: false,
        };
        let label = row.to.label();
        // "Copied" stands after the name for a moment, in the count's place.
        let copied = crate::full_name::just_copied(&label.clone().into(), cx);
        let several = row.total.connections > 1 && !copied;
        let count = several.then(|| self.unfold(i, row, t, cx));
        let name = crate::full_name::host_name(("dest", i), label, DEST_SIZE, t, cx);
        let name = div().flex().items_center().min_w_0().child(name);
        div()
            .id(("now-row", i))
            .test_support()
            .border_t_1()
            .border_color(t.line)
            .child(
                line()
                    .py(px(10.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .pr(px(12.))
                            .child(name.children(count)),
                    )
                    .child(tables::cell(WAY_COL).child(tables::way(way, t)))
                    .children(numbers(row.total, t.muted)),
            )
            .children(row.unfolds().then(|| crate::motion::Disclosure {
                id: row.to.label().into(),
                open,
                body: div().children(row.addresses.iter().map(|at| {
                    line()
                        .pb(px(10.))
                        .child(address_line(at, t.muted))
                        .child(tables::cell(WAY_COL))
                        .children(numbers(at.tally, t.muted))
                })),
                opening: None,
            }))
    }

    /// The count after the name, and the arrow, where there is one.
    fn unfold(&self, i: usize, row: &Row, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let words = div()
            .flex()
            .flex_none()
            .items_center()
            .ml(px(10.))
            .text_color(t.muted)
            .child(row.count());
        if !row.unfolds() {
            return words.into_any_element();
        }
        let to = row.to.clone();
        words
            .id(("unfold", i))
            .gap(px(6.))
            .cursor_pointer()
            .feedback()
            .ink(t.muted, t.ink)
            .child(crate::motion::chevron(
                self.unfolded.contains(&to),
                crate::motion::Closed::Right,
                t.muted,
            ))
            .keys()
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.unfolded.remove(&to) {
                    this.unfolded.insert(to.clone());
                }
                cx.notify();
            }))
            .test_support()
            .into_any_element()
    }
}

fn line() -> Div {
    div()
        .flex()
        .items_center()
        .text_size(px(DEST_SIZE))
        .line_height(px(17.))
}

/// An address under its destination: "203.0.113.10 · 2 connections".
fn address_line(at: &At, muted: Rgba) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .pl(px(20.))
        .flex()
        .items_center()
        .gap(px(10.))
        .text_color(muted)
        .child(div().font_family(fonts::MONO).child(at.address.to_string()))
        .child(at.tally.count())
}

/// Its speed and how long it has been open.
fn numbers(tally: Tally, muted: Rgba) -> [Div; 2] {
    [rate(tally.speed_bytes), tables::since(tally.open)].map(|said| {
        tables::cell(NUMBER_COL)
            .flex()
            .justify_end()
            .text_color(muted)
            .font_family(fonts::MONO)
            .child(said)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const API: &str = "api.example";

    const API_AT: [u8; 4] = [203, 0, 113, 10];
    const OTHER_AT: [u8; 4] = [203, 0, 113, 11];
    const NAMELESS: [u8; 4] = [198, 51, 100, 24];

    /// A direct connection to API.
    fn to(address: [u8; 4], port: u16) -> Connection {
        Connection {
            src: IpAddr::from([192, 0, 2, 10]),
            sport: port,
            dst: IpAddr::from(address),
            dport: 443,
            udp: false,
            bytes: 0,
            tunnel: None,
            name: Some(API.to_owned()),
        }
    }

    /// A destination is one row however many connections go there, by any
    /// address, TCP or UDP; another way to it is another row, and a host
    /// without a name is its address.
    #[test]
    fn a_destination_is_one_row() {
        let mut model = crate::model::demo();
        let udp = Connection {
            udp: true,
            ..to(API_AT, 2)
        };
        let through = Connection {
            tunnel: Some("acme".to_owned()),
            ..to(OTHER_AT, 4)
        };
        let nameless = Connection {
            name: None,
            ..to(NAMELESS, 5)
        };
        let connections = vec![to(API_AT, 1), udp, to(OTHER_AT, 3), through, nameless];
        let look = crake_proto::live::Live {
            connections: Some(connections),
            ..Default::default()
        };
        let (t0, live) = (Instant::now(), std::sync::Arc::make_mut(&mut model.live));
        live.add(look.clone(), t0);
        live.add(look, t0 + Duration::from_secs(1));
        let rows = right_now(&model, t0 + Duration::from_secs(5));
        let said: Vec<_> = rows
            .iter()
            .map(|r| {
                let Row { to, way_label, .. } = r;
                format!("{} {way_label}, {}", to.label(), r.count())
            })
            .collect();
        assert_eq!(
            said,
            [
                "api.example:443 direct, 3 connections \u{b7} 2 addresses",
                "api.example:443 ACME, 1 connection",
                "198.51.100.24:443 direct, 1 connection",
            ]
        );
        let unfolds: Vec<_> = rows.iter().map(Row::unfolds).collect();
        assert_eq!(unfolds, [true, false, false], "two addresses");
        assert_eq!(rows[0].total.open, Duration::from_secs(5));
    }
}
