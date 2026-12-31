//! The live list and the host it explains (tray-redesign, B and C).
use super::now::{Destination, Row};
use super::*;
use crate::controls::small_button;
use crake_proto::{
    LogEntry, LogKind,
    line::{Direct, Race},
};
use gpui_kit::ScrollHandle;

/// The list's sides; its scrollbar stands in the middle of the right one.
const MARGIN: f32 = 20.;
const ROW: f32 = 59.;
const ROWS_APART: f32 = 8.;
/// From one host to the next.
pub(super) const STEP: f32 = ROW + ROWS_APART;
/// Five hosts and a half: the half says there are more.
const ROWS_SHOWN: f32 = 5.5;

#[derive(Default)]
pub(super) struct Inspection {
    trigger: std::rc::Rc<std::cell::Cell<gpui_kit::Bounds<gpui_kit::Pixels>>>,
    /// Outer None shows every way; inner None selects Direct.
    pub filter: Option<Option<String>>,
    selected: Option<Destination>,
    pub(super) picker: Option<Destination>,
    order: std::collections::HashMap<Destination, usize>,
    reveal: bool,
    scroll: ScrollHandle,
    menu: ScrollHandle,
}

impl Inspection {
    fn toggle(&mut self, to: &Destination, model: &Model) {
        if self.picker.take().is_some() {
            return;
        }
        self.order = now::right_now(model, Instant::now())
            .into_iter()
            .enumerate()
            .map(|(i, r)| (r.to, i))
            .collect();
        if let Some(i) = self.order.get(to) {
            self.picker = Some(to.clone());
            self.menu.scroll_to_item(*i);
        }
    }

    fn sort(&self, rows: &mut [Row]) {
        rows.sort_by_key(|r| self.order.get(&r.to).copied().unwrap_or(usize::MAX));
    }

    /// Rates can change once a second. Keep both lists in the order the
    /// person opened, until they finish choosing. New hosts come last.
    pub fn hold_order(&mut self, rows: &mut [Row]) {
        if rows.is_empty() {
            self.picker = None;
            self.filter = None;
            self.selected = None;
        }
        if self.picker.is_some() {
            self.sort(rows);
        }
    }

    fn title(&self, count: usize, way_label: &str) -> String {
        if self.filter.is_some() {
            way_label.to_owned()
        } else if count == 1 {
            "1 host".to_owned()
        } else {
            format!("{count} hosts")
        }
    }
    fn includes(&self, tunnel_name: &Option<String>) -> bool {
        self.filter.as_ref().is_none_or(|f| f == tunnel_name)
    }

    fn select(&mut self, to: Destination) {
        self.reveal = self.picker.is_some();
        if !self.includes(&to.tunnel_name) {
            self.filter = None;
        }
        self.selected = Some(to);
        self.picker = None;
    }
}

impl Traffic {
    pub(super) fn filter(&mut self, tunnel_name: Option<String>, cx: &mut Context<Self>) {
        self.details = false;
        let state = &mut self.inspection;
        state.filter = (state.filter.as_ref() != Some(&tunnel_name)).then_some(tunnel_name);
        state.reveal = true;
        state.scroll.set_offset(Default::default());
        state.picker = None;
        cx.notify();
    }

    pub(super) fn inspect(
        &mut self,
        rows: &[Row],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = Theme::current(cx);
        let state = &mut self.inspection;
        if !rows.iter().any(|r| state.includes(&r.to.tunnel_name)) {
            state.filter = None;
        }
        let mut visible = rows
            .iter()
            .filter(|r| state.includes(&r.to.tunnel_name))
            .enumerate();
        let first = visible
            .next()
            .expect("the overview has at least one visible destination");
        let (index, row) = visible
            .find(|(_, r)| Some(&r.to) == state.selected.as_ref())
            .unwrap_or(first);
        state.selected = Some(row.to.clone());
        if std::mem::take(&mut state.reveal) {
            state.scroll.scroll_to_item(index);
        }
        if !rows.iter().any(|r| Some(&r.to) == state.picker.as_ref()) {
            state.picker = None;
        }
        let left = self.list(rows, row, window, cx);
        let right = div()
            .flex_1()
            .min_w_0()
            .p(px(20.))
            .border_l_1()
            .border_color(t.line)
            .child(
                div()
                    .mb(px(8.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Check a host"),
            )
            .child(self.picker(rows, &row.to, &t, cx))
            .child(crate::motion::turns(
                gpui_kit::ElementId::Name(format!("result:{:?}", row.to).into()),
                self.result(row, &t, cx),
                window,
                cx,
            ));
        div().flex().child(left).child(right)
    }

    /// A host less where the screen is too low for the whole window.
    fn list_height(&self) -> f32 {
        let shown = if self.max_height < HEIGHT {
            ROWS_SHOWN - 1.
        } else {
            ROWS_SHOWN
        };
        shown * STEP
    }

    fn list(&self, rows: &[Row], row: &Row, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let state = &self.inspection;
        let t = Theme::current(cx);
        let title = state.title(rows.len(), &row.way_label);
        let heading = div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(34.))
            .pl(px(12.))
            .mb(px(8.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(format!("Right now · {title}"))
            .child(crate::motion::comes(
                "clear-filter",
                state.filter.is_some(),
                small_button("show-all", "Show all", t.ink, None, &t)
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.inspection.filter = None;
                        this.inspection.reveal = true;
                        this.inspection.scroll.set_offset(Default::default());
                        cx.notify();
                    }))
                    .test_support(),
            ));
        let list = div()
            .id("destinations")
            .h(px(self.list_height()))
            .overflow_y_scroll()
            .track_scroll(&state.scroll)
            .pr(px(MARGIN))
            .children(
                rows.iter()
                    .enumerate()
                    .filter(|(_, r)| state.includes(&r.to.tunnel_name))
                    .take(tables::MOST_ROWS)
                    .map(|(i, r)| destination(i, r, r.to == row.to, cx)),
            )
            .test_support();
        div()
            .w(px(543.))
            .flex_none()
            .px(px(MARGIN))
            .py(px(16.))
            .child(heading)
            .child(
                crate::controls::over(
                    "hosts-live",
                    list,
                    crate::controls::Bar::in_margin(&state.scroll, px(MARGIN)),
                    window,
                    cx,
                )
                .mr(px(-MARGIN)),
            )
    }
    fn picker(&self, rows: &[Row], dest: &Destination, t: &Theme, cx: &mut Context<Self>) -> Div {
        let to = dest.clone();
        let bounds = self.inspection.trigger.clone();
        let trigger = div()
            .id("traffic-host")
            .relative()
            .child(
                canvas(move |area, _, _| bounds.set(area), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            )
            .h(px(37.))
            .pl(px(12.))
            .pr(px(10.))
            .border_1()
            .border_color(t.line_strong)
            .rounded(px(6.))
            .flex()
            .gap(px(10.))
            .items_center()
            .cursor_pointer()
            .keys()
            .child(host(dest.host()))
            .child(
                gpui_kit::svg()
                    .path("crake/chevron-down.svg")
                    .size(px(16.))
                    .flex_none()
                    .text_color(t.muted),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.inspection.toggle(&to, this.model.read(cx));
                cx.notify();
            }))
            .feedback()
            .fill(t.panel, t.accent_soft)
            .test_support();
        let menu = self.menu(rows, t, cx);
        div()
            .relative()
            .child(trigger)
            .child(
                div()
                    .absolute()
                    .bottom(px(41.))
                    .w_full()
                    .child(gpui_kit::deferred(crate::motion::comes(
                        "picker-visible",
                        self.inspection.picker.is_some(),
                        menu,
                    ))),
            )
    }

    fn outside_picker(
        &mut self,
        position: gpui_kit::Point<gpui_kit::Pixels>,
        cx: &mut Context<Self>,
    ) {
        if !self.inspection.trigger.get().contains(&position)
            && self.inspection.picker.take().is_some()
        {
            cx.notify();
        }
    }

    fn menu(&self, rows: &[Row], t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut names = HashSet::new();
        let mut repeated = HashSet::new();
        for r in rows.iter().take(tables::MOST_ROWS) {
            if !names.insert(r.to.host()) {
                repeated.insert(r.to.host());
            }
        }
        div()
            .id("host-options")
            .max_h(px(356.))
            .on_mouse_down_out(cx.listener(|this, e: &gpui_kit::MouseDownEvent, _, cx| {
                this.outside_picker(e.position, cx)
            }))
            .overflow_y_scroll()
            .track_scroll(&self.inspection.menu)
            .p(px(4.))
            .bg(t.panel)
            .rounded(px(8.))
            .border_1()
            .border_color(t.line_strong)
            .shadow_lg()
            .children(
                rows.iter()
                    .enumerate()
                    .take(tables::MOST_ROWS)
                    .map(|(i, r)| {
                        let selected = Some(&r.to) == self.inspection.picker.as_ref();
                        let to = r.to.clone();
                        div()
                            .id(("pick-host", i))
                            .flex()
                            .items_center()
                            .h(px(31.))
                            .mb(px(4.))
                            .px(px(8.))
                            .rounded(px(6.))
                            .cursor_pointer()
                            .child(host(if repeated.contains(&to.host()) {
                                format!("{} · {}", to.label(), r.way_label)
                            } else {
                                to.host()
                            }))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.inspection.select(to.clone());
                                cx.notify();
                            }))
                            .feedback()
                            .fill(
                                if selected { t.accent_soft } else { t.panel },
                                t.accent_soft,
                            )
                            .ink(if selected { t.accent } else { t.ink }, t.accent)
                            .test_support()
                    }),
            )
    }
    // practices-allow types: GPUI supplies key names as strings.
    pub(super) fn picker_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let Some(current) = self.inspection.picker.as_ref() else {
            return false;
        };
        let mut rows = now::right_now(self.model.read(cx), Instant::now());
        self.inspection.sort(&mut rows);
        let Some(i) = rows.iter().position(|r| &r.to == current) else {
            return false;
        };
        let last = rows.len().min(tables::MOST_ROWS) - 1;
        let next = match key {
            // practices-allow types: GPUI key name
            "up" => Some(i.saturating_sub(1)),
            // practices-allow types: GPUI key name
            "down" => Some((i + 1).min(last)),
            // practices-allow types: GPUI key name
            "home" => Some(0),
            // practices-allow types: GPUI key name
            "end" => Some(last),
            // practices-allow types: GPUI key names
            "enter" | "space" => {
                self.inspection.select(current.clone());
                None
            }
            // practices-allow types: GPUI key names
            "escape" | "tab" => {
                self.inspection.picker = None;
                None
            }
            _ => return false,
        };
        if let Some(n) = next {
            self.inspection.picker = Some(rows[n].to.clone());
            self.inspection.menu.scroll_to_item(n);
        }
        cx.stop_propagation();
        cx.notify();
        true
    }

    // practices-allow contracts: persisted LogEntry.reason is optional on the wire, including logs from older daemons.
    fn result(&self, row: &Row, t: &Theme, cx: &mut Context<Self>) -> Div {
        let model = self.model.read(cx);
        let body = div().mt(px(10.));
        let Some(ref tunnel) = row.to.tunnel_name else {
            return body.child("This host goes directly from this computer.");
        };
        let way = &row.way_label;
        let Some(active) = model
            .tunnels
            .iter()
            .find(|w| w.name == *tunnel && w.is() == crake_proto::TunnelState::Connected)
        else {
            return body.child(format!("{way} is no longer connected."));
        };
        if active.full_tunnel {
            return body.child(format!("{way} takes all traffic, including this host."));
        }
        let sentence = format!("This host goes through {way}.");
        let Some(entry) = decision(row, &model.log) else {
            return body.child(sentence);
        };
        let action = if entry.kind == LogKind::Undone {
            "Redo"
        } else {
            "Undo"
        };
        let paused = div()
            .id("traffic-paused")
            .text_size(px(13.))
            .text_color(t.muted)
            .child(format!("{action} unavailable"))
            .test_support();
        let reason = entry.reason.clone();
        let text = if entry.race.is_some() {
            sentence
        } else {
            reason.unwrap_or(sentence)
        };
        body.children(entry.race.map(|race| lanes(race, way, t)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .mt(px(2.))
                    .child(div().flex_1().font_weight(FontWeight::SEMIBOLD).child(text))
                    .child(paused),
            )
    }
}

fn decision<'a>(row: &Row, log: &'a [LogEntry]) -> Option<&'a LogEntry> {
    let e = log.iter().rev().find(|e| {
        e.tunnel == row.to.tunnel_name
            && matches!(e.kind, LogKind::Routed | LogKind::Undone)
            && row
                .addresses
                .iter()
                .any(|a| e.hosts.contains(&a.address.to_string()))
    })?;
    (e.hosts.len() == 1 && (row.learned || e.kind == LogKind::Undone)).then_some(e)
}

fn host(name: String) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .font_family(fonts::MONO)
        .text_size(px(13.))
        .child(name)
}

/// The way it goes, with the mark where Crake learned it.
fn way(row: &Row, routed: gpui_kit::Rgba) -> Div {
    let label = if row.to.tunnel_name.is_none() {
        "Direct".to_owned()
    } else {
        row.way_label.clone()
    };
    div()
        .w(px(96.))
        .flex()
        .items_center()
        .gap(px(8.))
        // practices-allow pop: a live host keeps its own mark, as in the graph above
        .children(row.learned.then(|| {
            gpui_kit::svg()
                .path("crake/mark-routed.svg")
                .flex_none()
                .size(px(14.))
                .text_color(routed)
        }))
        .child(div().min_w_0().truncate().child(label))
}

fn destination(
    i: usize,
    row: &Row,
    selected: bool,
    cx: &mut Context<Traffic>,
) -> impl IntoElement + use<> {
    let t = Theme::current(cx);
    let to = row.to.clone();
    let protocol = match (row.total.tcp, row.total.udp) {
        (true, true) => "TCP, UDP",
        (_, true) => "UDP",
        _ => "TCP",
    };
    div()
        .id(("inspect", i))
        .flex()
        .items_center()
        .px(px(12.))
        .gap(px(8.))
        .h(px(ROW))
        .mb(px(ROWS_APART))
        .rounded(px(6.))
        .cursor_pointer()
        .keys()
        .child(
            div().flex_1().min_w_0().child(host(to.host())).child(
                div()
                    .text_size(px(13.))
                    .text_color(t.muted)
                    .child(format!("{protocol} · {}", to.port)),
            ),
        )
        .child(way(row, t.accent))
        .child(
            div()
                .w(px(84.))
                .text_right()
                .font_family(fonts::MONO)
                .text_size(px(13.))
                .text_color(t.muted)
                .child(rate(row.total.speed_bytes)),
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.inspection.select(to.clone());
            cx.notify();
        }))
        .feedback()
        .fill(if selected { t.accent_soft } else { t.panel }, t.surface)
        .test_support()
}

fn lanes(race: Race, way_label: &str, t: &Theme) -> Div {
    let direct = match race.direct {
        Direct::NoAnswer { waited } => {
            format!("No reply in {}", crate::log_view::race_time(waited))
        }
        Direct::Refused => "Refused".into(),
        Direct::Unreachable => "Unreachable".into(),
    };
    let column = || div().flex().flex_col().whitespace_nowrap();
    let answer = div()
        .flex()
        .items_center()
        .child(div().w(answer_width(race.through)).h(px(2.)).bg(t.muted))
        .child(div().size(px(7.)).rounded_full().bg(t.ink));
    div()
        .flex()
        .gap(px(8.))
        .line_height(px(24.))
        .text_size(px(13.))
        .child(
            column()
                .w(px(64.))
                .flex_none()
                .child("Direct")
                .child(div().truncate().child(way_label.to_owned())),
        )
        .child(
            column()
                .flex_1()
                .child(waiting_lane(t.muted).h(px(24.)))
                .child(answer.h(px(24.))),
        )
        .child(
            column()
                .min_w(px(92.))
                .flex_none()
                .child(direct)
                .child(crate::log_view::race_time(race.through)),
        )
}

fn waiting_lane(muted: gpui_kit::Rgba) -> Div {
    let dots = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            const STEP: f32 = 4.;
            let mut x = bounds.left();
            while x + px(2.) <= bounds.right() {
                let dot = gpui_kit::Bounds::new(
                    gpui_kit::point(x, bounds.top()),
                    gpui_kit::size(px(2.), px(2.)),
                );
                window.paint_quad(gpui_kit::fill(dot, muted).corner_radii(px(1.)));
                x += px(STEP);
            }
        },
    )
    .flex_1()
    .h(px(2.));
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(dots)
        .child("×")
}

/// B draws 38 ms at 30% and 61 ms at 48%. Leave room for the dot
/// and keep very fast responses visible.
fn answer_width(elapsed: Duration) -> gpui_kit::Pixels {
    const LANE_PER_SECOND: f32 = 1160.;
    (px(elapsed.as_secs_f32() * LANE_PER_SECOND)).clamp(px(12.), px(108.))
}

#[test]
fn timing_lanes_distinguish_the_samples_and_keep_the_dot_inside() {
    assert_eq!(answer_width(Duration::from_micros(100)), px(12.));
    assert_eq!(
        f32::from(answer_width(Duration::from_millis(38))).round(),
        44.
    );
    assert_eq!(
        f32::from(answer_width(Duration::from_millis(61))).round(),
        71.
    );
    assert_eq!(answer_width(Duration::from_secs(2)), px(108.));
}
