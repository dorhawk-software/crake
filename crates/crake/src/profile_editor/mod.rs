//! Editing an OpenVPN 3 profile's text, for experts
//! (design/proposals/edit-ovpn-profile.html, A). Opened from tunnel
//! detail's Profile fact: the text as openvpn3 holds it, line numbers, the
//! inline certificates and keys folded into a line each and kept as they
//! are (`text`), changed lines tinted; Save gives openvpn3 the new text
//! under the same name and reconnects the tunnel when it's on. Three
//! departures from the proposal, all GPUI's editor's: a folded block is a
//! muted line of text, not a chip; a changed line's tint covers its text,
//! not the whole line; and the line numbers sit closer to the text.

#[cfg(test)]
mod tests;
pub mod text;

use std::sync::Arc;

use gpui_kit::component::input::{
    Editor, EditorState, InputEvent, RangeDecoration, RangeDecorationCollection,
    RangeDecorationStyle, TextDecoration, TextDecorationCollection,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    Entity, FocusHandle, FontWeight, HighlightStyle, Subscription, TestSupportExt, Window, div, px,
};

use crate::Request;
use crate::controls::small_button;
use crate::focus::Keys as _;
use crate::ovpn3::profile::Fetched;
use crate::theme::{Theme, fonts};

pub const WIDTH: f32 = 820.;
pub const HEIGHT: f32 = 640.;
/// The editor's text size (px), as the proposal draws it.
const CODE_SIZE: f32 = 13.;
const SIDE: f32 = 20.;
/// Around the question, whose block is wider than what it stands on.
const ASKED_SIDE: f32 = 34.;

/// Where a profile's text comes from and goes to: openvpn3, or a test's
/// stand-in.
pub trait Store: Send + Sync {
    fn fetch(&self, profile: &str) -> Result<Fetched, String>;
    fn replace(&self, profile: &str, text: &str) -> Result<(), String>;
}

/// This computer's openvpn3.
pub struct Openvpn3;

impl Store for Openvpn3 {
    fn fetch(&self, profile: &str) -> Result<Fetched, String> {
        crate::ovpn3::profile::fetch(profile)
    }
    fn replace(&self, profile: &str, text: &str) -> Result<(), String> {
        crate::ovpn3::profile::replace(profile, text)
    }
}

/// CRAKE_DEMO: the proposal's profile, and a save that works.
pub struct Demo;

// literal: the proposal's sample profile (design/proposals/edit-ovpn-profile.html)
impl Store for Demo {
    fn fetch(&self, _: &str) -> Result<Fetched, String> {
        let block = |tag: &str, lines: usize| {
            let body: String = (0..lines)
                .map(|_| "QUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFB\n")
                .collect();
            format!("<{tag}>\n{body}</{tag}>\n")
        };
        Ok(Fetched::Text(format!(
            "client\ndev tun\nproto udp\nremote vpn.nordbank.example 1194\nresolv-retry infinite\nnobind\nremote-cert-tls server\nroute 10.20.0.0 255.255.0.0\ndhcp-option DNS 10.8.0.1\ndhcp-option DOMAIN nordbank.internal\n{}{}{}{}verb 3\n",
            block("ca", 31),
            block("cert", 27),
            block("key", 28),
            block("tls-crypt", 21),
        )))
    }
    fn replace(&self, _: &str, _: &str) -> Result<(), String> {
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    Loading,
    Editing,
    Saving,
    Locked,
    /// Couldn't be read (gone, or openvpn3 said why).
    Unreadable(String),
}

pub struct ProfileEditor {
    tunnel: String,
    display: String,
    profile: String,
    editor: Entity<EditorState>,
    original: Option<text::Folded>,
    stage: Stage,
    /// openvpn3's refusal, or a folded line that can't be put back.
    note: Option<String>,
    changed: bool,
    /// Asked to close with changes not saved: it asks first
    /// (design/proposals/critique-2026-10-15, 1).
    leaving: bool,
    tint: Option<RangeDecorationCollection>,
    muted: Option<TextDecorationCollection>,
    store: Arc<dyn Store>,
    requests: async_channel::Sender<Request>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

/// Asks the app to close the window.
pub struct Close;

impl gpui_kit::EventEmitter<Close> for ProfileEditor {}

impl ProfileEditor {
    pub fn new(
        tunnel: String,
        display: String,
        profile: String,
        store: Arc<dyn Store>,
        requests: async_channel::Sender<Request>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let editor = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(true)
                .folding(false)
        });
        let subscriptions = vec![
            cx.subscribe_in(&editor, window, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.edited(cx);
                }
            }),
            cx.observe_window_appearance(window, |_, _, cx| {
                Theme::current(cx).sync_components(cx);
                cx.notify();
            }),
        ];
        let (fetching, named) = (Arc::clone(&store), profile.clone());
        cx.spawn_in(window, async move |this, cx| {
            let fetched = cx
                .background_executor()
                .spawn(async move { fetching.fetch(&named) })
                .await;
            let _ = this.update_in(cx, |this, window, cx| this.fetched(fetched, window, cx));
        })
        .detach();
        Self {
            tunnel,
            display,
            profile,
            editor,
            original: None,
            stage: Stage::Loading,
            note: None,
            changed: false,
            leaving: false,
            tint: None,
            muted: None,
            store,
            requests,
            // Focused as it opens: the keyboard reaches it (Tab, Escape).
            focus: {
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                focus
            },
            _subscriptions: subscriptions,
        }
    }

    /// For the journey (Linux's).
    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn stage_for_tests(&self) -> &Stage {
        &self.stage
    }

    fn fetched(
        &mut self,
        fetched: Result<Fetched, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.stage = match fetched {
            Ok(Fetched::Text(t)) => {
                let folded = text::fold(&t);
                let shown = folded.shown.clone();
                self.original = Some(folded);
                self.editor
                    .update(cx, |e, cx| e.set_value(shown, window, cx));
                self.shown_changed(window, cx);
                self.mute_folded(cx);
                Stage::Editing
            }
            Ok(Fetched::Locked) => Stage::Locked,
            Ok(Fetched::Missing) => Stage::Unreadable(format!(
                "OpenVPN 3 has no profile called {} any more.",
                self.profile
            )),
            Err(e) => Stage::Unreadable(format!("Couldn\u{2019}t read it from OpenVPN 3: {e}")),
        };
        cx.notify();
    }

    /// CRAKE_HINT=changed|leaving in demo mode (development): a line
    /// changed, and asked to leave.
    fn shown_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let hint = std::env::var("CRAKE_HINT").unwrap_or_default();
        if std::env::var_os("CRAKE_DEMO").is_none() || !matches!(&*hint, "changed" | "leaving") {
            return;
        }
        let value = self.editor.read(cx).value().replace(
            "route 10.20.0.0 255.255.0.0",
            "route 10.20.8.0 255.255.248.0",
        );
        self.editor
            .update(cx, |e, cx| e.set_value(value, window, cx));
        self.edited(cx);
        self.leaving = hint == "leaving";
    }

    /// The folded lines in the muted colour, so they read as placeholders.
    fn mute_folded(&mut self, cx: &mut Context<Self>) {
        let Some(original) = &self.original else {
            return;
        };
        let t = Theme::current(cx);
        let value = self.editor.read(cx).value().to_string();
        let mut ranges = Vec::new();
        for block in &original.blocks {
            if let Some(at) = value.find(&block.shown) {
                ranges.push(TextDecoration::new(
                    at..at + block.shown.len(),
                    HighlightStyle {
                        color: Some(t.muted.into()),
                        ..Default::default()
                    },
                ));
            }
        }
        let muted = self
            .editor
            .update(cx, |e, cx| e.create_decorations_collection(ranges, cx));
        self.muted = Some(muted);
    }

    /// The text changed: tint what differs from openvpn3's, and Save is there.
    fn edited(&mut self, cx: &mut Context<Self>) {
        let Some(original) = &self.original else {
            return;
        };
        let value = self.editor.read(cx).value().to_string();
        self.changed = value != original.shown;
        self.note = None;
        let t = Theme::current(cx);
        let tint: Vec<RangeDecoration> = text::changed_lines(&original.shown, &value)
            .into_iter()
            .map(|r| {
                RangeDecoration::new(r)
                    .with_style(RangeDecorationStyle::Fill)
                    .with_color(t.accent_soft.into())
            })
            .collect();
        match &self.tint {
            Some(c) => c.set(tint, cx),
            None => {
                let c = self
                    .editor
                    .update(cx, |e, cx| e.create_range_decorations_collection(tint, cx));
                self.tint = Some(c);
            }
        }
        cx.notify();
    }

    /// Save and reconnect: the folded blocks back in, openvpn3 given the
    /// text; refused, nothing changed and it says why.
    pub fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(original) = &self.original else {
            return;
        };
        if !self.changed || self.stage != Stage::Editing {
            return;
        }
        let value = self.editor.read(cx).value().to_string();
        let whole = match text::unfold(&value, &original.blocks) {
            Ok(whole) => whole,
            Err(why) => {
                self.note = Some(why);
                cx.notify();
                return;
            }
        };
        self.stage = Stage::Saving;
        self.note = None;
        cx.notify();
        let (store, profile) = (Arc::clone(&self.store), self.profile.clone());
        cx.spawn_in(window, async move |this, cx| {
            let saved = cx
                .background_executor()
                .spawn(async move { store.replace(&profile, &whole) })
                .await;
            let _ = this.update(cx, |this, cx| match saved {
                Ok(()) => {
                    let _ = this
                        .requests
                        .send_blocking(Request::Reconnect(this.tunnel.clone()));
                    cx.emit(Close);
                }
                Err(why) => {
                    this.stage = Stage::Editing;
                    this.note = Some(why);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// ×, the way out or Escape: closes, unless there are changes not saved;
    /// then it asks first, under the title. Nothing is thrown away by one key.
    fn close(&mut self, cx: &mut Context<Self>) {
        if self.changed && self.stage == Stage::Editing {
            self.leaving = true;
            cx.notify();
        } else {
            cx.emit(Close);
        }
    }

    fn escape(&mut self, cx: &mut Context<Self>) {
        if self.leaving {
            self.keep_editing(cx);
        } else {
            self.close(cx);
        }
    }

    fn keep_editing(&mut self, cx: &mut Context<Self>) {
        self.leaving = false;
        cx.notify();
    }

    /// "Leave without saving?" under the title, Keep editing first.
    fn leave_question(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        div().px(px(ASKED_SIDE)).child(
            crate::controls::asked(t)
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Leave without saving?"),
                )
                .child(
                    div()
                        .mt(px(2.))
                        .text_size(px(13.))
                        .text_color(t.muted)
                        .child(format!(
                            "Your changes to {}\u{2019}s profile will be lost.",
                            self.display
                        )),
                )
                .child(
                    div()
                        .mt(px(10.))
                        .flex()
                        .gap(px(8.))
                        .child(
                            small_button("keep-editing", "Keep editing", t.ink, None, t)
                                .keys()
                                .on_click(cx.listener(|this, _, _, cx| this.keep_editing(cx)))
                                .test_support(),
                        )
                        .child(
                            small_button("discard", "Discard changes", t.danger, None, t)
                                .keys()
                                .on_click(cx.listener(|_, _, _, cx| cx.emit(Close)))
                                .test_support(),
                        ),
                ),
        )
    }

    /// The way out says what it does.
    fn way_out(&self) -> &'static str {
        if self.changed {
            "Don\u{2019}t save"
        } else {
            "Close"
        }
    }

    fn footer(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let (note, bad) = match (&self.note, &self.stage) {
            (Some(n), _) => (n.clone(), true),
            (None, Stage::Saving) => ("Giving OpenVPN 3 the new text\u{2026}".to_owned(), false),
            _ if !self.changed => (
                "Nothing changed yet. Certificates and keys stay folded, kept as they are."
                    .to_owned(),
                false,
            ),
            _ => (
                format!(
                    "Saving gives OpenVPN 3 the new text under the same name and reconnects {}.",
                    self.display
                ),
                false,
            ),
        };
        let can_save = self.changed && self.stage == Stage::Editing;
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(SIDE))
            .py(px(14.))
            .border_t_1()
            .border_color(t.line)
            .child(crate::motion::inked(
                "note",
                bad,
                crate::motion::Inks {
                    off: t.muted,
                    on: t.danger,
                },
                div().flex_1().min_w_0().text_size(px(13.)).child(note),
            ))
            .child(
                small_button("cancel", self.way_out(), t.ink, None, t)
                    .h(px(36.))
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| this.close(cx)))
                    .test_support(),
            )
            .child(
                save_button(can_save, t)
                    .keys()
                    .on_click(cx.listener(|this, _, window, cx| this.save(window, cx)))
                    .test_support(),
            )
    }
}

/// "Save and reconnect", tinted until something changed.
fn save_button(on: bool, t: &Theme) -> gpui_kit::Stateful<gpui_kit::Div> {
    use gpui_kit::AnimationExt as _;
    let (tint, quiet) = (t.surface, t.line_strong);
    let (teal, ink) = (t.accent, t.accent_ink);
    let face = div()
        .size_full()
        .px(px(16.))
        .flex()
        .items_center()
        .rounded(px(6.))
        .child("Save and reconnect")
        .with_spring("face", crate::motion::toward(on), move |face, phase| {
            face.bg(phase.interpolate(tint, teal))
                .text_color(phase.interpolate(quiet, ink))
        });
    div()
        .id("save")
        .h(px(36.))
        .flex_none()
        .rounded(px(6.))
        .font_weight(FontWeight::BOLD)
        .whitespace_nowrap()
        .when(on, |b| b.cursor_pointer())
        .child(face)
}

impl Render for ProfileEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::current(cx);
        let system = crate::chrome::system_buttons(cx);
        let header = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(crate::chrome::HEADER_HEIGHT))
            .flex_none()
            .pl(crate::chrome::header_left(cx, px(SIDE)))
            .when(system, crate::chrome::on_buttons_line)
            .pr(px(12.))
            .border_b_1()
            .border_color(t.line)
            .on_mouse_down(gpui_kit::MouseButton::Left, |_, window, _| {
                window.start_window_move()
            })
            .child(
                div()
                    .text_size(px(17.))
                    .font_weight(FontWeight::BOLD)
                    .child(format!("{}\u{2019}s profile", self.display)),
            )
            .child(
                div()
                    .font_family(fonts::MONO)
                    .text_size(px(13.))
                    .text_color(t.muted)
                    .child(self.profile.clone()),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(t.muted)
                    .child("in OpenVPN 3"),
            )
            .child(div().flex_1())
            .when(!system, |h| {
                h.child(
                    crate::chrome::close_button(&t)
                        .keys()
                        .on_click(cx.listener(|this, _, _, cx| this.close(cx)))
                        .test_support(),
                )
            });
        let say = |text: String| div().flex_1().p(px(SIDE)).text_color(t.muted).child(text);
        let body = match &self.stage {
            Stage::Loading => say("Reading it from OpenVPN 3\u{2026}".to_owned()).into_any_element(),
            Stage::Locked => say(format!(
                "{}\u{2019}s profile is locked in OpenVPN 3: its text can\u{2019}t be shown or changed here.",
                self.display
            ))
            .into_any_element(),
            Stage::Unreadable(why) => say(why.clone()).into_any_element(),
            Stage::Editing | Stage::Saving => div()
                .flex_1()
                .min_h_0()
                .pt(px(10.))
                .pl(px(8.))
                .font_family(fonts::MONO)
                .text_size(px(CODE_SIZE))
                .child(
                    Editor::new(&self.editor)
                        .appearance(false)
                        .readonly(self.stage == Stage::Saving || self.leaving)
                        .h_full(),
                )
                .into_any_element(),
        };
        div()
            .id("profile-editor")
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
                match e.keystroke.key.as_str() {
                    _ if crate::focus::closes_window(e) => this.escape(cx),
                    "escape" => this.escape(cx),
                    // Asking: Enter keeps editing, as Escape does.
                    "enter" if this.leaving => this.keep_editing(cx),
                    _ => {}
                }
            }))
            .child(header)
            .children(
                self.leaving
                    .then(|| crate::motion::arrives("asked", self.leave_question(&t, cx))),
            )
            .child(body)
            .children(
                (matches!(self.stage, Stage::Editing | Stage::Saving) && !self.leaving)
                    .then(|| crate::motion::arrives("footer", self.footer(&t, cx))),
            )
    }
}
