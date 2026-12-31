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
mod examples;
mod general;
mod learning;
mod managed;
mod names;
mod peek;
mod preview;
mod privacy;
mod reveal;
mod search;
mod titles;
mod transitions;
mod tray_row;
mod tunnels;
mod widgets;

#[cfg(test)]
mod tests;

// What the sections share.
use self::about::about;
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
const NAV_TOP: f32 = 20.;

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
                "Crake skips tunnels that are off.",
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
                "DNS looks up the address of a site. Whoever does the lookup sees its name.",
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
                "What to share with someone helping you.",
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
    transitions: transitions::Transitions,
    search: Entity<InputState>,
    scroll: gpui_kit::ScrollHandle,
    internal: bool,
    online: bool,
    sample_report: bool,
    /// The select whose options are showing.
    open_select: Option<&'static str>,
    rule_error: Option<&'static str>,
    never_input: Entity<InputState>,
    /// "Clear log…" was pressed once: ask before clearing.
    confirm_clear: bool,
    /// "Remove…" was pressed on this tunnel: ask before removing.
    removing: Option<String>,
    /// The setting whose plain-words explanation is showing.
    hints: std::collections::HashSet<Titled>,
    /// What the examples are looked at with, where it isn't the setting.
    peeks: std::collections::HashMap<Titled, peek::Choice>,
    /// Diagnostics' report: where it stands, said under its row while
    /// Diagnostics is shown (`Report::left`).
    report: diagnostics::Report,
    focus: FocusHandle,
    target: FocusHandle,
    found: Option<Titled>,
    _subscriptions: Vec<Subscription>,
}

/// Asks the app to close the window.
pub struct Close;

impl gpui_kit::EventEmitter<Close> for Settings {}

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let settings_main_scroll = self.scroll.clone();
        let t = Theme::current(cx);
        let model = self.model.read(cx).clone();
        let (title, lede, _) = self.section.info();
        self.update_transitions(window, cx);
        let body: AnyElement = match self.section {
            Section::Tunnels => self.tunnels(&model, &t, window, cx).into_any_element(),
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
                    if this.open_select.is_some()
                        || this.rule_error.is_some()
                        || this.confirm_clear
                        || this.removing.is_some()
                    {
                        this.open_select = None;
                        this.rule_error = None;
                        this.removing = None;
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
                        .pt(px(24.))
                        .pr(px(24.))
                        .pb(px(32.))
                        .pl(px(24.))
                        .child(
                            // No title bar: the window moves by this top strip
                            // and the heading (not by its controls: a drag
                            // started there would swallow their clicks).
                            // With macOS's own buttons (`chrome`) it stays, empty:
                            // the page keeps its place.
                            div()
                                .absolute()
                                .top(px(8.))
                                .right(px(8.))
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
                                .w_full()
                                .opacity(self.transitions.page_opacity())
                                .child(
                                    div()
                                        .text_size(px(21.))
                                        .line_height(px(28.))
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
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Find a setting"));
        let subscriptions = vec![
            cx.subscribe_in(
                &search,
                window,
                |this, _, event: &InputEvent, window, cx| this.find(event, window, cx),
            ),
            cx.observe(&model, |_, _, cx| cx.notify()),
            cx.observe_global::<Prefs>(|_, cx| cx.notify()),
            cx.subscribe_in(
                &never_input,
                window,
                |this, _, event: &InputEvent, window, cx| this.edit_rule(event, window, cx),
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
            transitions: Default::default(),
            search,
            scroll: gpui_kit::ScrollHandle::new(),
            online: false,
            sample_report: false,
            internal: false,
            open_select: crate::controls::opened(),
            rule_error: None,
            never_input,
            confirm_clear: false,
            removing: None,
            hints: section.initial_examples(),
            peeks: Default::default(),
            report: diagnostics::Report::shown(),
            focus,
            target: cx.focus_handle().tab_index(0).tab_stop(true),
            found: None,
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
            .w(px(224.))
            .overflow_y_scroll()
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
                    .px(px(12.))
                    .pb(px(16.))
                    .child(
                        div()
                            .text_size(px(21.))
                            .line_height(px(28.))
                            .font_weight(FontWeight::BOLD)
                            .child("Settings"),
                    )
                    .test_support(),
            );
        nav = nav.child(
            div()
                .id("find-setting")
                .mx(px(4.))
                .mb(px(16.))
                .h(px(34.))
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(8.))
                .bg(t.panel)
                .rounded(px(6.))
                .border_1()
                .border_color(t.line_strong)
                .child(
                    svg()
                        .path("crake/search.svg")
                        .size(px(20.))
                        .mx(px(-2.))
                        .text_color(t.muted),
                )
                .child(Input::new(&self.search).appearance(false).px(px(0.)))
                .test_support(),
        );
        let query = self.search.read(cx).value();
        let mut found = false;
        for (i, section) in Section::ALL.into_iter().enumerate() {
            let Some(hit) = section.hit(&query) else {
                continue;
            };
            found = true;
            let (label, _, icon) = section.info();
            let selected = self.section == section;
            nav = nav.child(
                div()
                    .id(("section", i))
                    .w_full()
                    .py(px(10.))
                    .px(px(12.))
                    .mb(px(8.))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .rounded(px(6.))
                    .when(selected, |b| {
                        b.bg(t.panel).font_weight(FontWeight::SEMIBOLD)
                    })
                    .feedback()
                    .when(!selected, |b| {
                        b.font_weight(FontWeight::NORMAL)
                            .fill(t.surface, t.nav_hover)
                    })
                    .cursor_pointer()
                    .child(svg().path(icon).size(px(20.)).flex_none().text_color(t.ink))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(label)
                            .children(hit.map(|s| sub(s.title(), t))),
                    )
                    .keys()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.visit(section, hit, window, cx);
                    }))
                    .test_support(),
            );
        }
        nav.when(!found, |d| {
            d.child(div().p(px(8.)).child("No matching section."))
        })
    }
}
