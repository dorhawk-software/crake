//! Traffic (design/proposals/traffic-window.html, decided with the user
//! 2026-10-14): what goes where, live. The graph is the point: this
//! computer, the ways out (each tunnel that's up, and direct), the busiest
//! destinations of each, and packets ticking along every path; under it
//! the last five minutes, then the tables as the detail. Opened from the
//! panel's footer. craked is asked once a second while it's open (D-Bus
//! `Live`), and each tunnel's hosts every few seconds; nothing is asked
//! once it's closed.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::{
    Context, Div, Entity, FocusHandle, FontWeight, Stateful, Subscription, TestSupportExt, Window,
    canvas, div, px,
};

use crate::Request;
use crate::model::Model;
use crate::theme::{Theme, fonts};

mod graph;
mod history;
mod inspect;
mod now;
mod strip;
mod tables;
mod wires;

/// The machine a way's tunnel goes through, as a frame its box stands
/// in, named above it, a long name cut and shown whole when pointed at
/// (design/proposals/through-a-machine.html, O: one more tone, `line`).
fn frame(
    machine: &crake_proto::link::Machine,
    centre_y: f32,
    t: &Theme,
    cx: &gpui_kit::App,
) -> impl IntoElement {
    div()
        .absolute()
        .left(px(WAY_X - WAY_W / 2. - FRAME_SIDE))
        .top(px(centre_y - WAY_H / 2. - FRAME_TOP))
        .w(px(WAY_W + 2. * FRAME_SIDE))
        .h(px(WAY_H + FRAME_TOP + FRAME_SIDE))
        .rounded(px(14.))
        .bg(t.line)
        .child(
            div()
                .mt(px(4.))
                .mx(px(8.))
                .flex()
                .justify_center()
                .line_height(px(16.))
                .text_color(t.muted)
                .child(crate::full_name::host_name(
                    gpui_kit::ElementId::Name(format!("machine:{}", machine.0).into()),
                    machine.0.clone(),
                    MACHINE_SIZE,
                    t,
                    cx,
                )),
        )
}

/// The machine's name on its frame (px).
const MACHINE_SIZE: f32 = 12.;

#[cfg(test)]
mod tests;

use self::graph::{
    FRAME_SIDE, FRAME_TOP, Flows, HOST_X, ME_H, ME_W, ME_X, TICK_GAP, TICK_W, WAY_H, WAY_W, WAY_X,
    rate,
};
use crate::focus::Keys as _;
use crate::motion::HoverExt as _;

pub const WIDTH: f32 = 920.;
/// The window's height with its whole list, and with a host less where the
/// screen is lower: the list scrolls, the window around it needn't.
const HEIGHT: f32 = 957.;
const LOWER: f32 = HEIGHT - inspect::STEP;

/// The window's height, at most the screen's.
pub fn height() -> f32 {
    let fits = crate::place::window_height(HEIGHT);
    if fits < HEIGHT { fits.min(LOWER) } else { fits }
}
/// craked is asked this often while the window is open.
const POLL: Duration = Duration::from_secs(1);
/// Each tunnel's hosts ("Where things go"), every this many looks.
const HOSTS_EVERY: u32 = 5;
/// Where a destination's rate ends (right-aligned).
const RATE_RIGHT: f32 = 894.;
const RATE_W: f32 = 68.;
/// A destination's name in the graph (px).
const HOST_SIZE: f32 = 12.;
/// The window's inset: the title row and its columns start where every
/// other window's do (design/proposals/audit-2026-10-17.html, 10).
const SIDE: f32 = 20.;
/// What it holds starts here: the graph's own edge.
const BODY: f32 = 28.;

/// What CRAKE_OPEN calls "Where things go".
const PLACES: &str = "places";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Now,
    Rules,
}

impl Tab {
    /// Its name and how many it lists; a count nobody has isn't 0, none is
    /// said.
    fn drawn(self, open: Self, count: Option<usize>, t: &Theme) -> Stateful<Div> {
        let (id, label) = match self {
            Self::Now => ("tab-now", "Right now"),
            Self::Rules => ("tab-rules", "Where things go"),
        };
        let selected = self == open;
        div()
            .id(id)
            .py(px(10.))
            .flex()
            .items_baseline()
            .gap(px(4.))
            .cursor_pointer()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(if selected { t.ink } else { t.muted })
            .when(selected, |d| d.border_b_2().border_color(t.accent))
            .child(label)
            .children(count.map(|n| {
                div()
                    .id((id, n))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(t.muted)
                    .child(n.to_string())
                    .test_support()
            }))
    }
}

pub struct Traffic {
    wires: wires::Wires,
    chart_hover: crate::timeline::Hover,
    inspection: inspect::Inspection,
    requests: async_channel::Sender<Request>,
    paused: bool,
    details: bool,
    model: Entity<Model>,
    tab: Tab,
    flows: Flows,
    /// The first paths are there when the window opens, not drawn in.
    settled: bool,
    max_height: f32,
    /// Whose addresses show ("Right now").
    unfolded: HashSet<now::Destination>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

/// Asks the app to close the window.
pub struct Close;

impl gpui_kit::EventEmitter<Close> for Traffic {}

impl Traffic {
    pub fn new(
        model: Entity<Model>,
        requests: async_channel::Sender<Request>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = vec![
            cx.observe(&model, |_, _, cx| cx.notify()),
            cx.observe_window_appearance(window, |_, _, cx| {
                Theme::current(cx).sync_components(cx);
                cx.notify();
            }),
        ];
        // The counters every second, and each tunnel's hosts every few,
        // for as long as the window is there.
        let tunnels = model.clone();
        let actions = requests.clone();
        cx.spawn(async move |this, cx| {
            let mut n = 0u32;
            loop {
                if requests.send(Request::Live).await.is_err() {
                    return;
                }
                if n.is_multiple_of(HOSTS_EVERY) {
                    let names: Vec<String> = tunnels.read_with(cx, |m, _| {
                        m.tunnels.iter().map(|t| t.name.clone()).collect()
                    });
                    for name in names {
                        let _ = requests.send(Request::Detail(name)).await;
                    }
                }
                n += 1;
                cx.background_executor().timer(POLL).await;
                if this.update(cx, |_, _| {}).is_err() {
                    return;
                }
            }
        })
        .detach();
        Self {
            wires: Default::default(),
            chart_hover: Default::default(),
            requests: actions,
            inspection: inspect::Inspection::default(),
            paused: false,
            details: at_start() == Tab::Rules,
            model,
            tab: at_start(),
            flows: Flows::default(),
            settled: false,
            unfolded: HashSet::new(),
            max_height: height(),
            // Focused as it opens: the keyboard reaches it (Tab, Escape).
            focus: {
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                focus
            },
            _subscriptions: subscriptions,
        }
    }

    fn moving(&self, cx: &gpui_kit::App) -> bool {
        crate::motion::enabled(cx) && !self.paused
    }

    fn graph_key(
        &self,
        muted: gpui_kit::Rgba,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (id, legend) = if self.moving(cx) {
            ("packet-key", "Faster dots mean more traffic.")
        } else {
            ("width-key", "Thicker lines mean more traffic.")
        };
        crate::motion::turns(
            id,
            div().text_size(px(13.)).text_color(muted).child(legend),
            window,
            cx,
        )
    }

    /// The graph: boxes and names over the paths and their dots.
    fn graph(
        &mut self,
        model: &Model,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let ways = graph::ways(model);
        let l = graph::layout(&ways);
        // Every path one grey: a way is told by its name, a decision by the
        // tick (design/proposals/audit-2026-10-17.html, 1).
        let paths = graph::paths(&ways, &l, t.muted);
        let moving = self.moving(cx);
        let now = Instant::now();
        self.flows.step(&paths, now, moving);
        if !self.settled && model.live.rates.is_some() {
            self.flows.settle(now);
            self.settled = true;
        }
        let mut painted = self.flows.painted(paths, now);
        self.wires
            .update(&ways, &mut painted, self.inspection.filter.as_ref());
        if moving && (self.flows.any_moving() || painted.iter().any(|p| p.drawn < 1.)) {
            window.request_animation_frame();
        }
        let (line, accent) = (t.line_strong, t.accent);
        let origin = self.wires.origin.clone();
        let mut g = self
            .wires
            .area(cx)
            .relative()
            .w_full()
            .h(px(l.height))
            .child(
                canvas(
                    move |bounds, _, _| origin.set(bounds.origin),
                    move |bounds, _, window, _| {
                        graph::paint(&painted, line, accent, bounds.origin, !moving, window);
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(
                div()
                    .absolute()
                    .left(px(ME_X - ME_W / 2.))
                    .top(px(l.me - ME_H / 2.))
                    .w(px(ME_W))
                    .h(px(ME_H))
                    .rounded(px(8.))
                    .bg(t.surface)
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("This computer"),
            );
        for (way, (cy, hosts)) in ways.iter().zip(&l.ways) {
            let route = way.tunnel.clone();
            let selected = self.inspection.filter.as_ref() == Some(&route);
            if let Some(machine) = &way.machine {
                g = g.child(frame(machine, *cy, t, cx));
            }
            // Every way the same, by tone: teal is for decisions, not for
            // which way (design/proposals/critique-2026-10-15, 2).
            g = g.child(
                div()
                    .id(gpui_kit::ElementId::Name(
                        format!("way:{}", way.label).into(),
                    ))
                    .absolute()
                    .left(px(WAY_X - WAY_W / 2.))
                    .top(px(cy - WAY_H / 2.))
                    .w(px(WAY_W))
                    .h(px(WAY_H))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .keys()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.filter(route.clone(), cx);
                    }))
                    .feedback()
                    .fill(
                        if selected { t.accent_soft } else { t.surface },
                        t.accent_soft,
                    )
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .text_color(if selected { t.accent } else { t.ink })
                            .max_w(px(122.))
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(px(18.))
                            .child(way.label.clone()),
                    )
                    .child(
                        div()
                            .font_family(fonts::MONO)
                            .text_size(px(12.))
                            .line_height(px(15.))
                            .text_color(t.muted)
                            .child(rate(way.rate)),
                    )
                    .test_support(),
            );
            for (dest, hy) in way.hosts.iter().zip(hosts) {
                if dest.learned {
                    g = g.child(
                        div()
                            .id(gpui_kit::ElementId::Name(
                                format!("tick:{}:{}", way.label, dest.label).into(),
                            ))
                            .absolute()
                            .left(px(HOST_X - TICK_W - TICK_GAP))
                            .top(px(hy - TICK_W / 2.))
                            .size(px(TICK_W))
                            .child(
                                gpui_kit::svg()
                                    .path("crake/mark-routed.svg")
                                    .size(px(TICK_W))
                                    .text_color(t.accent),
                            )
                            .test_support(),
                    );
                }
                g = g
                    .child(
                        div()
                            .id(gpui_kit::ElementId::Name(
                                format!("dest:{}:{}", way.label, dest.label).into(),
                            ))
                            .absolute()
                            // practices-allow pop: each live endpoint reserves space for its own tick
                            .left(px(if dest.learned {
                                HOST_X
                            } else {
                                HOST_X - TICK_W - TICK_GAP
                            }))
                            .top(px(hy - 9.))
                            .w(px(RATE_RIGHT - RATE_W - HOST_X - 8.))
                            .h(px(18.))
                            .font_family(fonts::MONO)
                            .text_size(px(HOST_SIZE))
                            // practices-allow pop: "and N more" is a row of its own, never a host's
                            .text_color(if dest.more { t.muted } else { t.ink })
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            // A host's name copies on a click, as in the
                            // tables below (`full_name`); "and N more" isn't one.
                            .map(|d| {
                                if dest.more {
                                    d.child(dest.label.clone())
                                } else {
                                    d.child(crate::full_name::host_name(
                                        gpui_kit::ElementId::Name(
                                            format!("copy:{}:{}", way.label, dest.label).into(),
                                        ),
                                        dest.label.clone(),
                                        HOST_SIZE,
                                        t,
                                        cx,
                                    ))
                                }
                            })
                            .test_support(),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(RATE_RIGHT - RATE_W))
                            .top(px(hy - 9.))
                            .w(px(RATE_W))
                            .h(px(18.))
                            .flex()
                            .justify_end()
                            .font_family(fonts::MONO)
                            .text_size(px(12.))
                            .text_color(t.muted)
                            .child(rate(dest.rate)),
                    );
            }
        }
        g.test_support()
    }

    fn tabs(
        &self,
        listed: Option<&[now::Row]>,
        rules: &[tables::Row],
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut bar = crate::controls::tab_bar(t.line)
            .mx(px(BODY))
            .mt(px(8.))
            .gap(px(22.));
        for tab in [Tab::Now, Tab::Rules] {
            let count = match tab {
                Tab::Now => listed.map(<[_]>::len),
                Tab::Rules => Some(rules.len()),
            };
            bar = bar.child(
                tab.drawn(self.tab, count, t)
                    .keys()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tab = tab;
                        cx.notify();
                    }))
                    .test_support(),
            );
        }
        bar
    }

    fn detail(
        &self,
        model: &Model,
        now: &[now::Row],
        rules: &[tables::Row],
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let body = div().px(px(BODY)).pb(px(20.));
        match self.tab {
            Tab::Now => match model.live.lists_connections() {
                Some(false) => body.child(note(
                    "Crake couldn\u{2019}t list the connections. The ways out above are live.",
                    t,
                )),
                None => body.child(note("Looking\u{2026}", t)),
                Some(true) if now.is_empty() => body.child(note("No connections open.", t)),
                Some(true) => body.child(self.now_table(now, t, cx)),
            },
            Tab::Rules => body.child(tables::table(rules, t, cx)),
        }
    }
}

/// Right now; CRAKE_OPEN=places (development): "Where things go".
fn at_start() -> Tab {
    match crate::controls::opened() {
        Some(PLACES) => Tab::Rules,
        _ => Tab::Now,
    }
}

/// A line where a table would be.
fn note(text: &'static str, t: &Theme) -> Div {
    div()
        .py(px(14.))
        .text_size(px(13.))
        .text_color(t.muted)
        .child(text)
}

impl Render for Traffic {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::current(cx);
        let model = self.model.read(cx).clone();
        let mut now_rows = now::right_now(&model, Instant::now());
        self.inspection.hold_order(&mut now_rows);
        let listed = (model.live.lists_connections() == Some(true)).then_some(now_rows.as_slice());
        let rule_rows = tables::where_things_go(&model);
        let total = model
            .live
            .rates
            .as_ref()
            .map(|r| r.direct + r.tunnels.values().sum::<f64>());
        let system = crate::chrome::system_buttons(cx);
        let key = self.graph_key(t.muted, window, cx);
        let header = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(57.))
            .flex_none()
            .border_b_1()
            .border_color(t.line)
            .pl(crate::chrome::header_left(cx, px(SIDE)))
            .when(system, crate::chrome::on_buttons_line)
            .pr(px(12.))
            .on_mouse_down(gpui_kit::MouseButton::Left, |_, window, _| {
                window.start_window_move()
            })
            .child(
                div()
                    .id("traffic-title")
                    .text_size(px(17.))
                    .font_weight(FontWeight::BOLD)
                    .child("Traffic")
                    .test_support(),
            )
            .child(key)
            .child(div().flex_1())
            .when_some(total, |h, total| {
                h.child(
                    div()
                        .font_family(fonts::MONO)
                        .text_size(px(13.))
                        .text_color(t.muted)
                        .child(format!("{} in all", rate(total))),
                )
            })
            // practices-allow pop: the system draws the buttons or it doesn't
            .when(!system, |h| h.child(close_button(&t, cx)));
        let header = header.when(crate::motion::enabled(cx), |h| {
            h.child(
                crate::controls::small_button(
                    "pause-flow",
                    if self.paused {
                        "Show motion"
                    } else {
                        "Pause motion"
                    },
                    t.ink,
                    None,
                    &t,
                )
                .keys()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.paused = !this.paused;
                    cx.notify();
                }))
                .test_support(),
            )
        });
        let header = header.child(
            crate::controls::small_button(
                "traffic-details",
                if self.details { "Overview" } else { "Details" },
                t.ink,
                None,
                &t,
            )
            .keys()
            .on_click(cx.listener(|this, _, _, cx| {
                this.details = !this.details;
                this.inspection.picker = None;
                cx.notify();
            }))
            .test_support(),
        );
        let lower = if self.details || now_rows.is_empty() {
            div()
                .child(self.tabs(listed, &rule_rows, &t, cx))
                .child(self.detail(&model, &now_rows, &rule_rows, &t, cx))
        } else {
            self.inspect(&now_rows, window, cx)
        };
        let lower = crate::motion::turns(
            if self.details { "tables" } else { "inspection" },
            lower,
            window,
            cx,
        );
        let graph = self.graph(&model, &t, window, cx);
        let body_scroll = crate::controls::scroll_handle("traffic-body", window, cx);
        let body = div()
            .id("body")
            .flex_none()
            .max_h(px(self.max_height - 58.))
            .overflow_y_scroll()
            .track_scroll(&body_scroll)
            .child(div().pt(px(1.)).child(graph))
            .child(self.strip(&model, &t, cx))
            .child(lower);
        let body = crate::controls::over(
            "body",
            body,
            crate::controls::Bar::in_margin(&body_scroll, px(20.)),
            window,
            cx,
        );
        div()
            .id("traffic")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .bg(t.panel)
            .map(|card| crate::chrome::card_edge(card, t.line))
            .overflow_hidden()
            .text_color(t.ink)
            .font_family(fonts::UI)
            .text_size(px(14.))
            .line_height(px(20.))
            .capture_key_down(cx.listener(|this, e: &gpui_kit::KeyDownEvent, _, cx| {
                this.picker_key(&e.keystroke.key, cx);
            }))
            .on_key_down(crate::focus::tab_moves)
            .on_key_down(cx.listener(|_, e: &gpui_kit::KeyDownEvent, _, cx| {
                if e.keystroke.key == "escape" || crate::focus::closes_window(e) {
                    cx.emit(Close);
                }
            }))
            .child(header)
            .child(body)
    }
}

fn close_button(t: &Theme, cx: &mut Context<Traffic>) -> impl IntoElement {
    crate::chrome::close_button(t)
        .keys()
        .on_click(cx.listener(|_, _, _, cx| cx.emit(Close)))
        .test_support()
}
