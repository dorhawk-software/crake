//! Settings (design/screens/settings.html): General, Learning, Names,
//! Privacy & log, Managed by IT, About. craked's settings go over D-Bus;
//! the app's own (appearance, notifications, the bird, start at login,
//! helpdesk copies) live in `prefs`.

use crate::motion::HoverExt;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, Entity, FocusHandle, FontWeight, Pixels, Stateful, Subscription,
    TestSupportExt, Window, div, px, svg,
};

use crate::Request;
use crate::model::Model;
use crate::prefs::Prefs;
use crate::theme::{Theme, fonts};

mod about;
mod diagnostics;
mod general;
mod learning;
mod managed;
mod names;
mod privacy;
mod titles;
mod tray_row;
mod tunnels;
mod widgets;

#[cfg(test)]
mod tests;

// What the sections share.
use self::about::{about, bird};
use self::managed::managed;
use self::titles::Titled;
use self::widgets::{Title, group, row, row_below, select, sub, toggle};
use crate::controls::{asked, small_button};
use crate::focus::Keys as _;

pub const WIDTH: f32 = 1040.;

pub const HEIGHT: f32 = 820.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    Tunnels,
    General,
    Learning,
    Names,
    Privacy,
    Managed,
    Diagnostics,
    About,
}

/// Above the sidebar's heading (settings.html), where no window buttons sit.
const NAV_TOP: f32 = 16.;

impl Section {
    const ALL: [Section; 8] = [
        Self::Tunnels,
        Self::General,
        Self::Learning,
        Self::Names,
        Self::Privacy,
        Self::Managed,
        Self::Diagnostics,
        Self::About,
    ];

    /// Its place in the sidebar (its element id there is
    /// `("section", position)`): for tests, which click it.
    #[cfg(test)]
    pub fn position(self) -> usize {
        Self::ALL
            .iter()
            .position(|s| *s == self)
            .unwrap_or_default()
    }

    /// Title, lede and icon, as in settings.html.
    fn info(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Tunnels => (
                "Tunnels",
                "The VPNs Crake can use, in the order it tries them.",
                "crake/section-tunnels.svg",
            ),
            Self::General => (
                "General",
                "How Crake starts and how it tells you things.",
                "crake/section-general.svg",
            ),
            Self::Learning => (
                "Learning",
                "How Crake decides what needs a tunnel.",
                "crake/section-learning.svg",
            ),
            Self::Names => (
                "Names",
                "Which DNS answers which names.",
                "crake/section-names.svg",
            ),
            Self::Privacy => (
                "Privacy & log",
                "What Crake remembers, and for how long.",
                "crake/section-privacy.svg",
            ),
            Self::Managed => (
                "Managed by IT",
                "Tunnels your organisation set up for you.",
                "crake/section-managed.svg",
            ),
            Self::Diagnostics => (
                "Diagnostics",
                "When something isn\u{2019}t working and someone is looking into it with you.",
                "crake/section-diagnostics.svg",
            ),
            Self::About => (
                "About",
                // Shown with the Latin name linked (see `render`).
                "Named after the corncrake, Crex crex.",
                // About is Crake itself.
                "crake/bird.svg",
            ),
        }
    }
}

/// A row being dragged in "Try tunnels in this order".
#[derive(Clone)]
struct Dragged {
    from: usize,
    label: String,
    t: Theme,
}

impl Render for Dragged {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let t = &self.t;
        div()
            .h(px(40.))
            .w(px(300.))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(10.))
            .bg(t.panel)
            .border_1()
            .border_color(t.line_strong)
            .rounded(px(6.))
            .font_family(fonts::UI)
            .text_size(px(14.))
            .text_color(t.ink)
            .font_weight(FontWeight::SEMIBOLD)
            .child(
                svg()
                    .path("crake/grip.svg")
                    .size(px(16.))
                    .text_color(t.muted),
            )
            .child(self.label.clone())
    }
}

pub struct Settings {
    model: Entity<Model>,
    requests: async_channel::Sender<Request>,
    section: Section,
    /// The select whose options are showing.
    open_select: Option<&'static str>,
    /// Add was pressed on the never list.
    adding_never: bool,
    never_input: Entity<InputState>,
    /// "Clear log…" was pressed once: ask before clearing.
    confirm_clear: bool,
    /// "Remove…" was pressed on this tunnel: ask before removing.
    removing: Option<String>,
    /// The setting whose plain-words explanation is showing.
    hint: Option<Titled>,
    /// Diagnostics' report: where it stands, said under its row while
    /// Diagnostics is shown (`Report::left`).
    report: diagnostics::Report,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

/// Asks the app to close the window.
pub struct Close;

impl gpui_kit::EventEmitter<Close> for Settings {}

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let settings_main_scroll = crate::controls::scroll_handle("settings-main", window, cx);
        let t = Theme::current(cx);
        let model = self.model.read(cx).clone();
        let (title, lede, _) = self.section.info();
        let body: AnyElement = match self.section {
            Section::Tunnels => self.tunnels(&model, &t, cx).into_any_element(),
            Section::General => self.general(&t, cx).into_any_element(),
            Section::Learning => self.learning(&model, &t, window, cx).into_any_element(),
            Section::Names => self.names(&model, &t, cx).into_any_element(),
            Section::Privacy => self.privacy(&model, &t, cx).into_any_element(),
            Section::Managed => managed(&model, &t).into_any_element(),
            Section::Diagnostics => self.diagnostics(&t, cx).into_any_element(),
            Section::About => about(&t, cx).into_any_element(),
        };
        let failed = model
            .failed
            .as_ref()
            .filter(|(_, at)| at.elapsed() < crate::model::FAILURE_SHOWN)
            .map(|(text, _)| text.clone());

        let system = crate::chrome::system_buttons(cx);
        div()
            .id("settings")
            .track_focus(&self.focus)
            .size_full()
            .flex()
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
                    if this.open_select.is_some() || this.adding_never || this.confirm_clear {
                        this.open_select = None;
                        this.adding_never = false;
                        this.confirm_clear = false;
                        cx.notify();
                    } else {
                        cx.emit(Close);
                    }
                }
            }))
            .child(self.nav(&t, cx))
            .child(
                crate::controls::over(
                    "settings-main",
                    div()
                        .id("main")
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .overflow_y_scroll()
                        .pt(px(14.))
                        .pr(px(16.))
                        .pb(px(32.))
                        .pl(px(36.))
                        .child(
                            // No title bar: the window moves by this top strip
                            // and the heading (not by its controls: a drag
                            // started there would swallow their clicks).
                            // With macOS's own buttons (`chrome`) it stays, empty:
                            // the page keeps its place.
                            div()
                                .h(px(32.))
                                .flex()
                                .justify_end()
                                .on_mouse_down(gpui_kit::MouseButton::Left, |_, window, _| {
                                    window.start_window_move()
                                })
                                .when(!system, |strip| {
                                    strip.child(
                                        crate::chrome::close_button(&t)
                                            .keys()
                                            .on_click(cx.listener(|_, _, _, cx| cx.emit(Close)))
                                            .test_support(),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .max_w(px(660.))
                                .pr(px(20.))
                                .child(
                                    div()
                                        .text_size(px(26.))
                                        .line_height(px(38.))
                                        .font_weight(FontWeight::BOLD)
                                        .on_mouse_down(
                                            gpui_kit::MouseButton::Left,
                                            |_, window, _| window.start_window_move(),
                                        )
                                        .child(title),
                                )
                                .child(if self.section == Section::About {
                                    // The corncrake's Latin name is its call.
                                    div()
                                        .mt(px(4.))
                                        .flex()
                                        .text_color(t.muted)
                                        .child("Named after the corncrake,\u{a0}")
                                        .child(
                                            div()
                                                .id("crex")
                                                .italic()
                                                .underline()
                                                .text_color(t.ink)
                                                .cursor_pointer()
                                                .child("Crex crex")
                                                .keys()
                                                .on_click(|_, _, cx| {
                                                    cx.open_url(
                                                        "https://en.wikipedia.org/wiki/Corn_crake",
                                                    )
                                                }),
                                        )
                                        .child(".")
                                } else {
                                    div().mt(px(4.)).text_color(t.muted).child(lede)
                                })
                                .child(body)
                                .when_some(failed, |c, text| {
                                    c.child(
                                        div()
                                            .mt(px(14.))
                                            .text_size(px(13.))
                                            .text_color(t.danger)
                                            .child(text),
                                    )
                                }),
                        )
                        .track_scroll(&settings_main_scroll),
                    crate::controls::Bar::in_margin(&settings_main_scroll, px(16.)),
                    window,
                    cx,
                )
                .flex_1()
                .min_w_0()
                .h_full(),
            )
    }
}

impl Settings {
    pub fn new(
        model: Entity<Model>,
        requests: async_channel::Sender<Request>,
        section: Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let never_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Host, network or **.name"));
        let subscriptions = vec![
            cx.observe(&model, |_, _, cx| cx.notify()),
            cx.observe_global::<Prefs>(|_, cx| cx.notify()),
            cx.subscribe_in(
                &never_input,
                window,
                |this, input, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        let item = input.read(cx).value().trim().to_owned();
                        if !item.is_empty() {
                            let mut list = this.model.read(cx).setting_list("never");
                            if !list.contains(&item) {
                                list.push(item);
                                this.set("never", list.join("\n"));
                            }
                        }
                        input.update(cx, |f, cx| f.set_value("", window, cx));
                        this.adding_never = false;
                        cx.notify();
                    }
                },
            ),
            cx.observe_window_appearance(window, |_, _, cx| {
                Theme::current(cx).sync_components(cx);
                cx.notify();
            }),
        ];
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            model,
            requests,
            section,
            open_select: crate::controls::opened(),
            adding_never: false,
            never_input,
            confirm_clear: false,
            removing: None,
            // CRAKE_HINT=<setting> (development): that explanation shows.
            hint: std::env::var("CRAKE_HINT")
                .ok()
                .and_then(|h| Titled::named(&h)),
            report: diagnostics::Report::shown(),
            focus,
            _subscriptions: subscriptions,
        }
    }

    /// The panel's "Diagnostics": the section, as a press on it shows it.
    pub(crate) fn show_diagnostics(&mut self, cx: &mut Context<Self>) {
        self.section = Section::Diagnostics;
        cx.notify();
    }

    fn set(&self, key: &str, value: String) {
        self.requests
            .send_blocking(Request::Setting(key.to_owned(), value))
            .ok();
    }

    /// Change one of the app's own preferences, and keep it.
    fn pref(cx: &mut Context<Self>, change: impl FnOnce(&mut Prefs)) {
        let prefs = cx.global_mut::<Prefs>();
        change(prefs);
        prefs.save();
    }

    fn nav(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        // macOS draws its own window buttons over the sidebar's top
        // (`chrome`): the heading starts below them.
        let top = if crate::chrome::system_buttons(cx) {
            crate::chrome::HEADER_HEIGHT
        } else {
            NAV_TOP
        };
        let mut nav = div()
            .id("nav")
            .w(px(222.))
            .flex_none()
            .h_full()
            .pt(px(top))
            .px(px(12.))
            .bg(t.surface)
            // GPUI clips to a rectangle, not the card's rounded corners: the
            // nav rounds its own (the card's 12 px less its 1 px border).
            .when(!cfg!(windows), |nav| nav.rounded_l(px(11.)))
            .child(
                div()
                    .id("nav-title")
                    .on_mouse_down(gpui_kit::MouseButton::Left, |_, window, _| {
                        window.start_window_move()
                    })
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .pt(px(4.))
                    .px(px(10.))
                    .pb(px(16.))
                    .child(bird(px(22.), "crake/bird.svg", "crake/call.svg", t))
                    .child(
                        div()
                            .text_size(px(17.))
                            .font_weight(FontWeight::BOLD)
                            .child("Settings"),
                    )
                    .test_support(),
            );
        for (i, section) in Section::ALL.into_iter().enumerate() {
            let (label, _, icon) = section.info();
            let selected = self.section == section;
            nav = nav.child(
                div()
                    .id(("section", i))
                    .w_full()
                    .h(px(34.))
                    .px(px(10.))
                    .mb(px(2.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .rounded(px(6.))
                    .when(selected, |b| {
                        b.bg(t.panel).font_weight(FontWeight::SEMIBOLD)
                    })
                    .feedback()
                    .when(!selected, |b| {
                        b.font_weight(FontWeight::MEDIUM)
                            .fill(t.surface, t.nav_hover)
                    })
                    .cursor_pointer()
                    .child(svg().path(icon).size(px(18.)).text_color(t.ink))
                    .child(label)
                    .keys()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.section == Section::Diagnostics && section != Section::Diagnostics {
                            this.report.left();
                        }
                        this.section = section;
                        this.open_select = None;
                        this.adding_never = false;
                        this.confirm_clear = false;
                        cx.notify();
                    }))
                    .test_support(),
            );
        }
        nav
    }
}
