//! Tunnel detail (design/screens/tunnel-detail.html): one tunnel's facts,
//! who decides what goes through it, today's traffic through it with the
//! hosts it learned, its hosts (learned, pinned, from the gateway) with Pin
//! and Forget, and "Add a host". Opened from Settings → Tunnels.

use std::time::Duration;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, Entity, FocusHandle, FontWeight, Stateful, Subscription,
    TestSupportExt, Window, canvas, div, px, svg,
};

use crate::Request;
use crate::client::Tunnel;
use crate::model::{HostRow, Model, RowKind};
use crate::theme::{Theme, fonts};
use crake_proto::TunnelState;

mod add;
mod chart;
mod facts;
mod forgetting;
mod hosts;
mod leaving;
mod limit;
mod names;
mod path;
mod short_names;
mod stars;
pub(crate) use self::facts::protocol_name;
pub(crate) use self::hosts::{added_how, learned_how};

#[cfg(test)]
mod tests;

/// Decisions this close on the design's chart share a tick.
const MERGE_PX: f32 = 12.;

use self::chart::{now_minutes, today};
use self::facts::{facts, policy, title_row};
use crate::focus::Keys as _;

pub const WIDTH: f32 = 900.;

/// The scrolling body's scroll (`controls::scroll_handle`).
const BODY: &str = "tunnel-detail-body";

/// How often the hosts and the chart are asked for again while open.
const REFRESH: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Learned,
    Pinned,
    Gateway,
    Short,
}

pub struct TunnelDetail {
    tunnel: String,
    model: Entity<Model>,
    requests: async_channel::Sender<Request>,
    tab: Tab,
    add: Entity<InputState>,
    /// What was typed and sent to craked, until its answer.
    sent_text: Option<String>,
    /// Why craked didn't take what's in the field.
    refused_message: Option<String>,
    /// The add field's placeholder, as last set.
    hint: String,
    /// The line under the field, as last drawn (`stars::line`).
    under_text: String,
    /// The tallest the window may be (the screen's height, less a margin).
    max_height: f32,
    focus: FocusHandle,
    /// Where the pointer is on the chart (`crate::timeline`).
    chart_hover: crate::timeline::Hover,
    started: std::time::Instant,
    details: bool,
    adding: bool,
    /// "Add a host" was just opened: the window goes down with it.
    reveal_add: std::rc::Rc<std::cell::Cell<bool>>,
    selected: Option<jiff::Timestamp>,
    /// "Forget all…" asked, waiting for Keep them or Forget all.
    confirm_forget_all: bool,
    /// The hosts (`HostRow::target`) whose names are all shown.
    opened: std::collections::BTreeSet<String>,
    /// Rows asked to go, until they have folded.
    leaving: Vec<leaving::Leaving>,
    forgotten: Option<HostRow>,
    /// An OpenVPN 3 tunnel's profile is locked in openvpn3 (no "Edit…"),
    /// once known.
    profile_locked: Option<bool>,
    /// Where the host rows start in the body's scrolled content, as last
    /// drawn: only the rows in view are built (`hosts::rows_in_view`).
    rows_top: std::rc::Rc<std::cell::Cell<Option<f32>>>,
    /// The host it was opened on (the log's "Show in ACME"): its row is
    /// tinted, and scrolled into view once it's there.
    shown_host: Option<String>,
    scroll_to_host: std::cell::Cell<bool>,
    _subscriptions: Vec<Subscription>,
}

/// The open window closed when its tunnel isn't in the list any more.
pub(crate) fn close_removed(cx: &mut gpui_kit::App) {
    let shell = cx.global::<crate::Shell>();
    let Some((shown, handle)) = &shell.detail else {
        return;
    };
    let handle = *handle;
    if shell
        .model
        .read(cx)
        .tunnels
        .iter()
        .any(|t| t.name == *shown)
    {
        return;
    }
    cx.global_mut::<crate::Shell>().detail = None;
    let _ = handle.update(cx, |_, window, _| window.remove_window());
}

/// Asks the app to close the window.
pub struct Close;

impl gpui_kit::EventEmitter<Close> for TunnelDetail {}

impl Render for TunnelDetail {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::current(cx);
        let model = self.model.read(cx);
        let Some(tunnel) = model
            .tunnels
            .iter()
            .find(|x| x.name == self.tunnel)
            .cloned()
        else {
            // The service is out of reach (a removed tunnel's window closes:
            // `close_removed`).
            return div().id("tunnel-detail").into_any_element();
        };
        let rows = model
            .host_rows
            .get(&self.tunnel)
            .cloned()
            .unwrap_or_default();
        let traffic = today(model.tunnel_traffic.get(&self.tunnel));
        // Decisions about 12 px apart or closer share a tick (the design's
        // 836 px for the day so far).
        let span = now_minutes();
        let marks = model.marks_within(
            span,
            Some(&self.tunnel),
            span * MERGE_PX / chart::DESIGN_WIDTH,
        );
        let failed = self.recent_failure(cx);
        let on = tunnel.is() != TunnelState::Off;
        let max_height = self.max_height;

        // The window is the card: as tall as it needs, at most the screen.
        let fit = canvas(
            move |bounds, window, cx| {
                let want =
                    (f32::from(bounds.size.height) + crate::chrome::CARD_BORDERS).min(max_height);
                if (f32::from(window.viewport_size().height) - want).abs()
                    > crate::windows::FIT_SLACK
                {
                    window.defer(cx, move |window, _| {
                        window.resize(gpui_kit::size(px(WIDTH), px(want)));
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();

        // macOS draws its own window buttons top left (`chrome`): the
        // header starts after them, and has no close of Crake's.
        let system = crate::chrome::system_buttons(cx);
        let header = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(14.))
            .pl(crate::chrome::header_left(cx, px(24.)))
            .when(system, crate::chrome::on_buttons_line)
            .pr(px(12.))
            .border_b_1()
            .border_color(t.line)
            .on_mouse_down(gpui_kit::MouseButton::Left, |_, window, _| {
                window.start_window_move()
            })
            .child(
                header_button("back", &t)
                    .min_w_0()
                    .gap(px(12.))
                    .child(
                        svg()
                            .path("crake/detail-shield.svg")
                            .size(px(20.))
                            .text_color(t.muted),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(22.))
                            .line_height(px(28.))
                            .font_weight(FontWeight::BOLD)
                            .child(tunnel.display.clone()),
                    )
                    .when(tunnel.managed, |d| {
                        d.child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::NORMAL)
                                .text_color(t.muted)
                                .child("Managed"),
                        )
                    })
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| {
                        let _ = this.requests.send_blocking(Request::Settings);
                        cx.emit(Close);
                    }))
                    .test_support(),
            )
            .child(div().flex_1())
            .child(self.details_button(&t, cx))
            .child(crate::motion::turns(
                ("switch-state", on as usize),
                header_button("switch", &t)
                    .px(px(12.))
                    .border_1()
                    .border_color(t.line_strong)
                    // practices-allow pop: motion::turns fades the entire button
                    .when(!on, |d| d.bg(t.accent).text_color(t.accent_ink))
                    // The word every other place uses.
                    .child(match tunnel.is() {
                        TunnelState::Connecting => "Stop",
                        TunnelState::Off => "Switch on",
                        _ => "Switch off",
                    })
                    .keys()
                    .on_click(cx.listener(move |this, _, _, _| {
                        let _ = this
                            .requests
                            .send_blocking(Request::Switch(this.tunnel.clone(), !on));
                    }))
                    .test_support(),
                window,
                cx,
            ))
            .when(!system, |header| {
                header.child(
                    crate::chrome::close_button(&t)
                        .keys()
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(Close)))
                        .test_support(),
                )
            });

        let summary = self.summary(&tunnel, &t, cx);
        let top = div()
            .pt(px(16.))
            .px(px(24.))
            .child(crate::motion::turns(
                gpui_kit::SharedString::from(tunnel.state.clone()),
                summary,
                window,
                cx,
            ))
            .child(crate::motion::Disclosure {
                id: "connection-facts".into(),
                open: self.details,
                body: div()
                    .pb(px(12.))
                    .child(facts(&tunnel, self.profile_locked, &t, cx)),
                opening: None,
            })
            .child(self.chart(&tunnel.display, marks, &traffic, &t, cx));

        let body_scroll = crate::controls::scroll_handle(BODY, window, cx);
        if self.reveal_add.get() {
            body_scroll.scroll_to_bottom();
        }
        let body = div()
            .id("body")
            .flex_none()
            .max_h(px(max_height - 65.))
            .overflow_y_scroll()
            .track_scroll(&body_scroll)
            .test_support()
            .child(top)
            .child(self.hosts(&tunnel, &rows, failed, &t, window, cx));
        let bar = crate::controls::Bar::in_margin(&body_scroll, px(24.));
        let body = crate::controls::over("body", body, bar, window, cx);

        let card = div()
            .id("tunnel-detail")
            .track_focus(&self.focus)
            .relative()
            .w_full()
            .flex_none()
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
            .on_key_down(cx.listener(|_, e: &gpui_kit::KeyDownEvent, _, cx| {
                if e.keystroke.key == "escape" || crate::focus::closes_window(e) {
                    cx.emit(Close);
                }
            }))
            .child(header)
            .child(body)
            .child(fit);
        div()
            .w_full()
            .flex()
            .flex_col()
            .child(card)
            .into_any_element()
    }
}

fn header_button(id: &'static str, t: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(34.))
        .flex()
        .items_center()
        .rounded(px(6.))
        .text_color(t.ink)
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .on_mouse_down(gpui_kit::MouseButton::Left, |_, _, cx| {
            cx.stop_propagation()
        })
}

impl TunnelDetail {
    /// Folds the connection's facts open: a button like Switch off beside
    /// it (without an edge it read as a heading).
    fn details_button(&self, t: &Theme, cx: &Context<Self>) -> impl IntoElement {
        header_button("details", t)
            .px(px(12.))
            .border_1()
            .border_color(t.line_strong)
            .child(if self.details {
                "Hide details"
            } else {
                "Details"
            })
            .keys()
            .on_click(cx.listener(|this, _, _, cx| {
                this.details = !this.details;
                cx.notify();
            }))
            .test_support()
    }

    fn recent_failure(&self, cx: &Context<Self>) -> Option<String> {
        self.model
            .read(cx)
            .failed
            .as_ref()
            .filter(|(_, at)| at.elapsed() < crate::model::FAILURE_SHOWN)
            .map(|(text, _)| text.clone())
    }

    fn summary(&self, tunnel: &Tunnel, t: &Theme, cx: &mut Context<Self>) -> Div {
        div()
            .child(title_row(tunnel, t))
            .child(self.path(tunnel, t, cx))
            .child(self.note(tunnel, t, cx))
    }

    /// "Add a host"'s field (journey tests).
    #[cfg(test)]
    pub(crate) fn add_field(&self) -> Entity<InputState> {
        self.add.clone()
    }

    pub fn new(
        tunnel: String,
        model: Entity<Model>,
        requests: async_channel::Sender<Request>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let add = cx.new(|cx| InputState::new(window, cx));
        let subscriptions = vec![
            cx.observe_in(&model, window, |this, _, window, cx| {
                this.add_answered(window, cx);
                cx.notify();
            }),
            cx.subscribe_in(
                &add,
                window,
                |this, _, event: &InputEvent, _, cx| match event {
                    InputEvent::PressEnter { .. } => this.send_added(cx),
                    InputEvent::Change => {
                        // The line under the field follows what is typed.
                        this.refused_message = None;
                        cx.notify();
                    }
                    InputEvent::Focus | InputEvent::Blur => {}
                },
            ),
            cx.observe_window_appearance(window, |_, _, cx| {
                Theme::current(cx).sync_components(cx);
                cx.notify();
            }),
        ];
        // Its hosts and traffic now, and again every few seconds while open.
        let name = tunnel.clone();
        let ask = requests.clone();
        cx.spawn(async move |this, cx| {
            loop {
                if ask.send(Request::Detail(name.clone())).await.is_err() {
                    return;
                }
                cx.background_executor().timer(REFRESH).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
        })
        .detach();
        // An OpenVPN 3 profile: whether openvpn3 locked it (then no "Edit…").
        // Tests never ask this computer's openvpn3.
        let profile = model
            .read(cx)
            .tunnels
            .iter()
            .find(|x| x.name == tunnel && x.protocol == "openvpn3")
            .map(|x| x.gateway.clone());
        if let Some(profile) = profile.filter(|_| !cfg!(test)) {
            cx.spawn(async move |this, cx| {
                let locked = cx
                    .background_executor()
                    .spawn(async move { crate::ovpn3::profile::locked(&profile) })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.profile_locked = locked;
                    cx.notify();
                });
            })
            .detach();
        }
        let max_height = crate::place::max_window_height();
        Self {
            tunnel,
            model,
            requests,
            tab: Tab::Learned,
            add,
            sent_text: None,
            refused_message: None,
            hint: String::new(),
            under_text: String::new(),
            max_height,
            // Focused as it opens: the keyboard reaches it (Tab, Escape).
            focus: {
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                focus
            },
            chart_hover: crate::timeline::Hover::default(),
            started: std::time::Instant::now(),
            details: false,
            adding: false,
            reveal_add: std::rc::Rc::default(),
            selected: None,
            // CRAKE_HINT=forget-all in demo mode (development): asked.
            confirm_forget_all: std::env::var_os("CRAKE_DEMO").is_some()
                && std::env::var("CRAKE_HINT").is_ok_and(|v| v == "forget-all"),
            opened: std::collections::BTreeSet::new(),
            leaving: Vec::new(),
            forgotten: None,
            profile_locked: None,
            rows_top: std::rc::Rc::default(),
            shown_host: None,
            scroll_to_host: std::cell::Cell::new(false),
            _subscriptions: subscriptions,
        }
    }

    /// Show a host's row (the log's "Show in ACME"): its tab, the row
    /// tinted and scrolled into view (once its rows have come).
    pub fn show_host(&mut self, host: String, cx: &mut Context<Self>) {
        self.selected = None;
        let model = self.model.read(cx);
        let only_pinned = model
            .host_rows
            .get(&self.tunnel)
            .is_some_and(|rows| rows.iter().any(|r| r.target == host && kept_only(r)));
        self.tab = if only_pinned {
            Tab::Pinned
        } else {
            Tab::Learned
        };
        self.shown_host = Some(host);
        self.scroll_to_host.set(true);
        cx.notify();
    }

    /// The host shown from the log, for the journeys.
    #[cfg(test)]
    pub fn shown_host(&self) -> Option<&str> {
        self.shown_host.as_deref()
    }

    /// Ask the app for something that changes nothing here.
    fn ask(&self, request: Request) {
        let _ = self.requests.send_blocking(request);
    }

    fn send(&self, request: Request) {
        let _ = self.requests.send_blocking(request);
        // What changed shows at once, not at the next refresh.
        let _ = self
            .requests
            .send_blocking(Request::Detail(self.tunnel.clone()));
    }
}

/// A row only the Pinned tab has.
fn kept_only(r: &HostRow) -> bool {
    match r.kind {
        RowKind::Added => true,
        RowKind::Pinned => r.learned.is_none(),
        RowKind::Learned | RowKind::Direct | RowKind::Short => false,
    }
}
