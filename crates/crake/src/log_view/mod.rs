//! The full log (design/screens/log.html): every decision as a sentence with
//! its reason, by day, newest first; filters, search, the day's chart,
//! Copy for helpdesk (the report is in Settings → Diagnostics).

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClipboardItem, Context, Div, Entity, FocusHandle, FontWeight, PathBuilder,
    Pixels, Subscription, TestSupportExt, Window, canvas, div, point, px, svg,
};

use crake_proto::{LogEntry, LogKind};

use crate::model::{Day, Model, Row, Show};
use crate::theme::{Theme, fonts};

mod day_chart;
mod line;
mod race;
pub(crate) use race::spelled as race_time;
mod dates;
mod groups;
mod inspect;
mod movement;
pub(crate) use movement::{Tween, curve, fold_phase, track as slide, travel};
mod report;
mod rows;
mod story;

#[cfg(test)]
mod tests;

use crate::focus::Keys as _;
use crate::motion::HoverExt as _;

pub(super) fn open_at(at: jiff::Timestamp, cx: &mut App) {
    crate::windows::open_log(cx);
    if let Some(log) = cx
        .global::<crate::Shell>()
        .log
        .and_then(|w| w.downcast::<Log>())
    {
        let _ = log.update(cx, |view, window, cx| view.go_to(at, window, cx));
    }
}

pub const WIDTH: f32 = 980.;

/// The day chart's drawing (log.html: 940 × 84, baseline at 62).
const CHART_HEIGHT: f32 = 84.;

const BASELINE: f32 = CHART_HEIGHT - 1.;

/// The closest the day chart zooms in, in minutes.
const MIN_SPAN: f32 = 15.;

pub struct Log {
    model: Entity<Model>,
    search: Entity<InputState>,
    show: Show,
    /// A tunnel's name, or all.
    tunnel: Option<String>,
    picking_tunnel: bool,
    date: Option<jiff::civil::Date>,
    picking_day: bool,
    report: Option<report::Preview>,
    repeats: bool,
    motion: movement::Motion,
    measured: std::collections::HashMap<rows::RowKey, Pixels>,
    destination: Option<jiff::Timestamp>,
    jump: bool,
    days_scroll: gpui_kit::ScrollHandle,
    copied: bool,
    /// The day chart's zoom: (from, to) in minutes since midnight.
    view: Option<(f32, f32)>,
    /// Where the pointer is on the day chart, in minutes since midnight.
    hover: Option<f32>,
    plot: FocusHandle,
    hidden: Option<jiff::Timestamp>,
    linked: Vec<jiff::Timestamp>,
    /// A drag along the chart: where it started (x) and what was shown then.
    drag: Option<(f32, (f32, f32))>,
    /// The chart's left edge and width (window pixels), from its last paint.
    chart_geometry: std::rc::Rc<std::cell::Cell<(f32, f32)>>,
    focus: FocusHandle,
    /// The routed row under the pointer : it shows "Show in
    /// ACME" in its badge's place.
    pointed: Option<rows::RowKey>,
    /// The routed rows opened to their race.
    opened: std::collections::HashSet<rows::RowKey>,
    /// The routed rows' focus, kept by row: a row the keyboard is on shows
    /// "Show in ACME" too.
    row_focus: std::collections::HashMap<rows::RowKey, FocusHandle>,
    summaries: std::collections::HashMap<rows::RowKey, FocusHandle>,
    _subscriptions: Vec<Subscription>,
}

/// How the log opens at start (development).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AtStart {
    /// CRAKE_SHOW=log
    Log,
    /// CRAKE_SHOW=log:raced: the races open.
    Raced,
    /// CRAKE_SHOW=log@540-660: zoomed to those minutes.
    Zoomed,
}

impl AtStart {
    pub fn asked() -> Option<Self> {
        match std::env::var("CRAKE_SHOW").as_deref() {
            Ok("log") => Some(Self::Log),
            Ok("log:raced") => Some(Self::Raced),
            Ok(other) => other.strip_prefix("log@").map(|_| Self::Zoomed),
            Err(_) => None,
        }
    }
}

/// Asks the app to close the window.
pub struct Close;

impl gpui_kit::EventEmitter<Close> for Log {}

/// Asks the app to open tunnel detail on a host (tunnel, host): a routed
/// row's "Show in ACME".
pub struct ShowIn(pub String, pub String);

impl gpui_kit::EventEmitter<ShowIn> for Log {}

/// Asks the app for something from a row: a short name's question's
/// "Use ACME's".
pub struct Asks(pub crate::Request);

impl gpui_kit::EventEmitter<Asks> for Log {}

impl Render for Log {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let days_scroll = self.days_scroll.clone();
        let t = Theme::current(cx);
        let model = self.model.read(cx).clone();
        let day = self.current_day(cx);
        let summary = self.group_header(&day.rows, &t, cx);
        let rows = groups::fold(day.rows, &model.log, self.repeats);
        self.link_chart(&model);
        self.motion.remember(&rows, self.opened.iter().next(), cx);
        let list = self.rows(
            &day.title,
            rows,
            "Nothing to tell today. No host needed a decision.",
            &t,
            window,
            cx,
        );
        let body = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .pt(px(16.))
                    .px(px(20.))
                    .child(self.today_head(&model, &t, cx))
                    .child(self.day_chart(&model, &t, cx)),
            )
            .child(summary)
            .children(self.hidden.map(|at| self.reveal(at, &t, cx)))
            .child(self.motion.results(list, window, cx))
            .child(self.footer(&model.log, &t, cx));

        div()
            .id("log")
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
            .on_key_down(crate::focus::tab_moves)
            .on_key_down(cx.listener(|this, e: &gpui_kit::KeyDownEvent, _, cx| {
                if crate::focus::closes_window(e) {
                    cx.emit(Close);
                } else if e.keystroke.key == "escape" {
                    if this.report.is_some() {
                        this.report = None;
                        cx.notify();
                    } else if this.picking_day {
                        this.picking_day = false;
                        cx.notify();
                    } else if this.picking_tunnel {
                        this.picking_tunnel = false;
                        cx.notify();
                    } else {
                        cx.emit(Close);
                    }
                }
            }))
            .child(self.header(&t, cx))
            .child(self.filters(&model, &t, window, cx))
            .child(
                crate::controls::over(
                    "days",
                    div()
                        .id("days")
                        .flex_1()
                        .overflow_y_scroll()
                        .child(body)
                        .track_scroll(&days_scroll)
                        .test_support(),
                    crate::controls::Bar::in_margin(&days_scroll, px(rows::LIST_INSET)),
                    window,
                    cx,
                )
                .flex_1(),
            )
            .children(
                self.report
                    .as_ref()
                    .map(|report| self.preview(report.hide, &t, cx)),
            )
    }
}

/// The header's note on retention (Settings, "Keep the log for").
fn kept_for(days: &str) -> String {
    match days {
        "never" => "Not kept: only this session".to_owned(),
        "1" => "Kept for a day on this machine".to_owned(),
        d => format!("Kept for {d} days on this machine"),
    }
}

fn outline_button(
    id: &'static str,
    label: impl IntoElement,
    height: Pixels,
    t: &Theme,
) -> crate::motion::Hover {
    const PRESSED: f32 = 0.94;
    const HOVER: std::time::Duration = std::time::Duration::from_millis(160);
    let pressed = |mut color: gpui_kit::Rgba| {
        color.r *= PRESSED;
        color.g *= PRESSED;
        color.b *= PRESSED;
        color
    };
    div()
        .on_mouse_down(gpui_kit::MouseButton::Left, |_, _, cx| {
            cx.stop_propagation()
        })
        .id(id)
        .h(height)
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(t.line_strong)
        .text_size(px(13.))
        .rounded(px(6.))
        .bg(t.panel)
        .text_color(t.ink)
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .active(|s| {
            s.bg(pressed(t.accent_soft))
                .border_color(pressed(t.line_strong))
                .text_color(pressed(t.ink))
        })
        .feedback()
        .timed(HOVER)
        .fill(t.panel, t.accent_soft)
        .child(label)
}

impl Log {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Host, address or tunnel"));
        let subscriptions = vec![
            cx.observe(&model, |_, _, cx| cx.notify()),
            cx.subscribe(&search, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.filtered();
                    cx.notify();
                }
            }),
            cx.observe_window_appearance(window, |_, _, cx| {
                Theme::current(cx).sync_components(cx);
                cx.notify();
            }),
        ];
        let opened = match AtStart::asked() {
            Some(AtStart::Raced) => rows::raced(model.read(cx)),
            _ => Default::default(),
        };
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            model,
            search,
            show: Show::Everything,
            tunnel: None,
            picking_tunnel: crate::controls::opened() == Some("tunnel"),
            date: None,
            picking_day: false,
            report: None,
            repeats: false,
            motion: Default::default(),
            measured: Default::default(),
            destination: None,
            jump: false,
            days_scroll: gpui_kit::ScrollHandle::new(),
            copied: false,
            view: std::env::var("CRAKE_SHOW").ok().and_then(|v| {
                let (a, b) = v.strip_prefix("log@")?.split_once('-')?;
                Some((a.parse().ok()?, b.parse().ok()?))
            }),
            hover: None,
            plot: cx.focus_handle().tab_index(0).tab_stop(true),
            hidden: None,
            linked: Vec::new(),
            drag: None,
            chart_geometry: Default::default(),
            focus,
            pointed: None,
            opened,
            row_focus: std::collections::HashMap::new(),
            summaries: Default::default(),
            _subscriptions: subscriptions,
        }
    }

    /// Reveal the decision even when a previous search or filter hid it.
    pub fn go_to(&mut self, at: jiff::Timestamp, window: &mut Window, cx: &mut Context<Self>) {
        self.search
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.show = Show::Everything;
        self.tunnel = None;
        self.picking_tunnel = false;
        let local = at.to_zoned_datetime(jiff::tz::TimeZone::system());
        let today = local.date() == jiff::ZonedDateTime::now().date();
        self.date = (!today).then_some(local.date());
        self.report = None;
        self.hidden = None;
        self.picking_day = false;
        let log = &self.model.read(cx).log;
        let minute = |stamp: jiff::Timestamp| {
            stamp
                .as_second()
                .div_euclid(crate::units::SECS_PER_MINUTE as i64)
        };
        self.destination = log
            .iter()
            .filter_map(|e| e.ts.parse::<jiff::Timestamp>().ok())
            .filter(|&stamp| minute(stamp) == minute(at))
            .min_by_key(|stamp| stamp.as_nanosecond().abs_diff(at.as_nanosecond()));
        self.jump = self.destination.is_some();
        self.view = None;
        self.hover = today.then(|| {
            f32::from(local.hour()) * crate::units::MINUTES_PER_HOUR_F + f32::from(local.minute())
        });
        if !self.jump {
            self.days_scroll.set_offset(Default::default());
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn days(&self, cx: &Context<Self>) -> Vec<Day> {
        let search = self.search.read(cx).value().to_string();
        self.model
            .read(cx)
            .log_days(self.show, self.tunnel.as_deref(), &search)
    }

    /// The rows shown, as plain text for whoever helps.
    fn as_text(&self) -> String {
        let preview = self.report.as_ref().expect("copy from the open preview");
        let mut s = format!("Crake · {}", preview.day.title);
        let hide = preview.hide;
        let say = |t: &str| {
            if hide {
                crate::model::scrub(t)
            } else {
                t.to_owned()
            }
        };
        for r in &preview.day.rows {
            s += &format!("\n{}  {} {}", r.time, say(&r.text), say(&r.why));
        }
        s
    }

    fn copy_for_helpdesk(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.as_text()));
        self.copied = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(2))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.copied = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn header(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        // macOS draws its own window buttons top left (`chrome`): the
        // title starts after them, and there's no close of Crake's.
        let system = crate::chrome::system_buttons(cx);
        div()
            .id("header")
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(12.))
            .pl(crate::chrome::header_left(cx, px(20.)))
            .when(system, crate::chrome::on_buttons_line)
            .pr(px(20.))
            .border_b_1()
            .border_color(t.line)
            // No title bar: the window moves by its header.
            .on_mouse_down(gpui_kit::MouseButton::Left, |_, window, _| {
                window.start_window_move()
            })
            .child(
                div()
                    .id("log-title")
                    .text_size(px(20.))
                    .line_height(px(26.))
                    .font_weight(FontWeight::BOLD)
                    .child("Log")
                    .test_support(),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(t.muted)
                    .child(kept_for(self.model.read(cx).setting("log_days"))),
            )
            .child(div().flex_1())
            .child(
                outline_button("helpdesk", "Copy for helpdesk", px(34.), t)
                    .px(px(12.))
                    .keys()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.report = Some(report::Preview {
                            day: this.current_day(cx),
                            hide: true,
                        });
                        this.copied = false;
                        window.focus(&this.focus, cx);
                        cx.notify();
                    }))
                    .test_support(),
            )
            .when(!system, |header| {
                header.child(
                    crate::chrome::close_button(t)
                        .ml(px(4.))
                        .keys()
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(Close)))
                        .test_support(),
                )
            })
    }

    fn filters(
        &mut self,
        model: &Model,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        // One tinted bar; each kind wears the mark its rows wear.
        let mut kinds = div()
            .flex()
            .gap(px(4.))
            .p(px(4.))
            .rounded(px(10.))
            .relative()
            .bg(t.surface)
            .child(self.motion.sheet(self.show, window, cx));
        for (i, show) in Show::ALL.into_iter().enumerate() {
            let ink = t.ink;
            kinds = kinds.child(
                div()
                    .id(("show", i))
                    .h(px(32.))
                    .w(movement::width(show))
                    .justify_center()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .rounded(px(6.))
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(ink)
                    .cursor_pointer()
                    .children(mark(show, t).map(|(path, color)| {
                        svg().path(path).w(px(16.)).h(px(18.)).text_color(color)
                    }))
                    .child(show.label())
                    .feedback()
                    .ink(ink, t.accent)
                    .keys()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.show = show;
                        this.filtered();
                        cx.notify();
                    }))
                    .test_support(),
            );
        }

        let chosen = self
            .tunnel
            .as_ref()
            .and_then(|n| model.tunnels.iter().find(|x| &x.name == n))
            .map(|x| x.display.clone())
            .unwrap_or_else(|| "All tunnels".into());
        let mut picker = div().relative().child(
            div()
                .id("tunnel")
                .h(px(38.))
                .min_w(px(115.))
                .justify_between()
                .px(px(10.))
                .flex()
                .items_center()
                .gap(px(8.))
                .border_1()
                .border_color(t.line_strong)
                .rounded(px(6.))
                .bg(t.panel)
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .child(chosen)
                .child(
                    svg()
                        .path("crake/chevron-down.svg")
                        .size(px(14.))
                        .text_color(t.ink),
                )
                .keys()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.picking_tunnel = !this.picking_tunnel;
                    cx.notify();
                }))
                .test_support(),
        );
        if self.picking_tunnel {
            let mut options: Vec<(Option<String>, String)> = vec![(None, "All tunnels".into())];
            options.extend(
                model
                    .tunnels
                    .iter()
                    .map(|x| (Some(x.name.clone()), x.display.clone())),
            );
            let mut menu = div()
                .absolute()
                .top(px(38.))
                .right_0()
                .min_w(px(160.))
                .py(px(4.))
                .bg(t.panel)
                .border_1()
                .border_color(t.line_strong)
                .rounded(px(6.));
            for (i, (name, label)) in options.into_iter().enumerate() {
                let selected = self.tunnel == name;
                menu = menu.child(
                    div()
                        .id(("tunnel-option", i))
                        .px(px(10.))
                        .py(px(6.))
                        .cursor_pointer()
                        .when(selected, |b| b.bg(t.accent_soft))
                        .feedback()
                        .fill(t.panel, t.surface)
                        .child(label)
                        .keys()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.tunnel = name.clone();
                            this.filtered();
                            this.picking_tunnel = false;
                            cx.notify();
                        }))
                        .test_support(),
                );
            }
            picker = picker.child(gpui_kit::deferred(menu.occlude()).with_priority(1));
        }

        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.))
            .pt(px(16.))
            .when(crate::chrome::system_buttons(cx), |filters| {
                filters.pt(px(19.))
            })
            .px(px(20.))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .h(px(38.))
                    .text_size(px(14.))
                    .flex()
                    .items_center()
                    .pl(px(36.))
                    .pr(px(12.))
                    .border_1()
                    .border_color(t.line_strong)
                    .rounded(px(6.))
                    .bg(t.panel)
                    .child(
                        svg()
                            .path("crake/search.svg")
                            .size(px(18.))
                            .text_color(t.muted)
                            .absolute()
                            .left(px(10.))
                            .top(px(9.)),
                    )
                    .child(Input::new(&self.search).appearance(false).px(px(0.))),
            )
            .child(kinds)
            .child(picker)
    }
}

/// The mark a filter's rows wear, and its ink; everything has none.
fn mark(show: Show, t: &Theme) -> Option<(&'static str, gpui_kit::Rgba)> {
    match show {
        Show::Everything => None,
        Show::Routed => Some(("crake/log-sent.svg", t.accent)),
        Show::LeftAlone => Some(("crake/log-left.svg", t.muted)),
        Show::Undone => Some(("crake/log-undo.svg", t.muted)),
        Show::Tunnels => Some(("crake/log-event.svg", t.ink)),
    }
}
