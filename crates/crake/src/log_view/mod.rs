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
mod rows;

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

const BASELINE: f32 = 62.;

/// The closest the day chart zooms in, in minutes.
const MIN_SPAN: f32 = 15.;

pub struct Log {
    model: Entity<Model>,
    search: Entity<InputState>,
    show: Show,
    /// A tunnel's name, or all.
    tunnel: Option<String>,
    picking_tunnel: bool,
    earlier_days: bool,
    destination: Option<jiff::Timestamp>,
    jump: bool,
    days_scroll: gpui_kit::ScrollHandle,
    copied: bool,
    /// The day chart's zoom: (from, to) in minutes since midnight.
    view: Option<(f32, f32)>,
    /// Where the pointer is on the day chart, in minutes since midnight.
    hover: Option<f32>,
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
        let days = self.days(cx);

        let mut body = div().flex().flex_col();
        // Today always heads the list, with its chart, even when nothing matches.
        let mut days = days.into_iter().peekable();
        let today_rows = if days.peek().is_some_and(|d| d.title == "Today") {
            days.next().map(|d| d.rows).unwrap_or_default()
        } else {
            Vec::new()
        };
        body = body
            .child(
                div()
                    .pt(px(18.))
                    .px(px(20.))
                    .pb(px(8.))
                    .child(self.today_head(&model, &t, cx))
                    .child(self.day_chart(&model, &t, cx)),
            )
            .child(self.rows(
                "Today",
                today_rows,
                "Nothing to tell today. No host needed a decision.",
                &t,
                window,
                cx,
            ));

        let mut rest: Vec<Day> = days.collect();
        let more = rest.len() > 1;
        if !self.earlier_days {
            rest.truncate(1);
        }
        let count = rest.len();
        for (i, day) in rest.into_iter().enumerate() {
            body = body
                .child(
                    div()
                        .pt(px(22.))
                        .px(px(20.))
                        .pb(px(6.))
                        .text_size(px(18.))
                        .font_weight(FontWeight::BOLD)
                        .child(day.title.clone()),
                )
                .child(self.rows(&day.title, day.rows, "", &t, window, cx));
            if i + 1 == count && more && !self.earlier_days {
                body = body.child(
                    div().px(px(20.)).child(
                        outline_button("earlier", "Show earlier days", px(36.), &t)
                            .mt(px(8.))
                            .px(px(14.))
                            .keys()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.earlier_days = true;
                                cx.notify();
                            }))
                            .test_support(),
                    ),
                );
            }
        }
        body = body.child(div().h(px(20.)));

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
                    if this.picking_tunnel {
                        this.picking_tunnel = false;
                        cx.notify();
                    } else {
                        cx.emit(Close);
                    }
                }
            }))
            .child(self.header(&t, cx))
            .child(self.filters(&model, &t, cx))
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
                    &days_scroll,
                    window,
                    cx,
                )
                .flex_1(),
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
        .border_color(t.line)
        .rounded(px(6.))
        .bg(t.panel)
        .text_color(t.ink)
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .feedback()
        .fill(t.panel, t.surface)
        .child(label)
}

impl Log {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Host, address or tunnel"));
        let subscriptions = vec![
            cx.observe(&model, |_, _, cx| cx.notify()),
            cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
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
            earlier_days: false,
            destination: None,
            jump: false,
            days_scroll: gpui_kit::ScrollHandle::new(),
            copied: false,
            view: std::env::var("CRAKE_SHOW").ok().and_then(|v| {
                let (a, b) = v.strip_prefix("log@")?.split_once('-')?;
                Some((a.parse().ok()?, b.parse().ok()?))
            }),
            hover: None,
            drag: None,
            chart_geometry: Default::default(),
            focus,
            pointed: None,
            opened,
            row_focus: std::collections::HashMap::new(),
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
        let local = at.to_zoned(jiff::tz::TimeZone::system());
        let today = local.date() == jiff::Zoned::now().date();
        self.earlier_days = !today;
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
    fn as_text(&self, cx: &Context<Self>) -> String {
        let now = jiff::Zoned::now().strftime("%Y-%m-%d %H:%M %Z").to_string();
        let mut s = format!("Crake log, {now}\n");
        let hide = cx.global::<crate::prefs::Prefs>().hide_hosts;
        let say = |t: &str| {
            if hide {
                crate::model::scrub(t)
            } else {
                t.to_owned()
            }
        };
        for day in self.days(cx) {
            s += &format!("\n{}\n", day.title);
            for r in day.rows {
                // The copy keeps "System" for an event of no tunnel.
                let of = match r.kind {
                    LogKind::System if r.badge == "\u{2014}" => "System",
                    _ => r.badge.as_str(),
                };
                s += &format!("  {}  {}  [{}]\n", r.time, say(&r.text), of);
                if !r.why.is_empty() {
                    s += &format!("         {}\n", say(&r.why));
                }
            }
        }
        s
    }

    fn copy_for_helpdesk(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.as_text(cx)));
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
            .gap(px(8.))
            .py(px(10.))
            .pl(crate::chrome::header_left(cx, px(20.)))
            .when(system, crate::chrome::on_buttons_line)
            .pr(px(12.))
            .border_b_1()
            .border_color(t.line)
            // No title bar: the window moves by its header.
            .on_mouse_down(gpui_kit::MouseButton::Left, |_, window, _| {
                window.start_window_move()
            })
            .child(
                div()
                    .id("log-title")
                    .text_size(px(17.))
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
                outline_button(
                    "helpdesk",
                    crate::controls::helpdesk_word(self.copied),
                    px(36.),
                    t,
                )
                .px(px(12.))
                .keys()
                .on_click(cx.listener(|this, _, _, cx| this.copy_for_helpdesk(cx)))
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

    fn filters(&self, model: &Model, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        // One tinted bar; each kind wears the mark its rows wear.
        let mut kinds = div()
            .flex()
            .gap(px(2.))
            .p(px(2.))
            .rounded(px(8.))
            .bg(t.surface);
        for (i, show) in Show::ALL.into_iter().enumerate() {
            let selected = show == self.show;
            let ink = if selected { t.accent_ink } else { t.ink };
            kinds = kinds.child(
                div()
                    .id(("show", i))
                    .h(px(32.))
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .rounded(px(6.))
                    .when(selected, |b| b.bg(t.accent))
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(ink)
                    .cursor_pointer()
                    .children(mark(show, t).map(|(path, color)| {
                        svg().path(path).size(px(14.)).text_color(if selected {
                            ink
                        } else {
                            color
                        })
                    }))
                    .child(show.label())
                    .keys()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.show = show;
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
                .h(px(34.))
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
            .gap(px(14.))
            .pt(px(14.))
            .px(px(20.))
            .child(
                div()
                    .relative()
                    .w(px(260.))
                    .h(px(34.))
                    .text_size(px(13.))
                    .flex()
                    .items_center()
                    .pl(px(34.))
                    .pr(px(12.))
                    .border_1()
                    .border_color(t.line_strong)
                    .rounded(px(6.))
                    .bg(t.panel)
                    .child(
                        svg()
                            .path("crake/search.svg")
                            .size(px(16.))
                            .text_color(t.muted)
                            .absolute()
                            .left(px(10.))
                            .top(px(8.)),
                    )
                    .child(Input::new(&self.search).appearance(false).px(px(0.))),
            )
            .child(kinds)
            .child(div().flex_1())
            .child(picker)
    }
}

/// The mark a filter's rows wear, and its ink; everything has none.
fn mark(show: Show, t: &Theme) -> Option<(&'static str, gpui_kit::Rgba)> {
    match show {
        Show::Everything => None,
        Show::Routed => Some(("crake/mark-routed.svg", t.accent)),
        Show::LeftAlone => Some(("crake/mark-left-alone.svg", t.muted)),
        Show::Undone => Some(("crake/mark-undone.svg", t.muted)),
    }
}
