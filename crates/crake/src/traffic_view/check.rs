//! "Check a host": any name or address, typed or picked on the left, and
//! what came of each step (design/proposals/why-a-name-fails.html, A).

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{ClipboardItem, Entity, ScrollHandle};

use super::check_words::{self as words, Came, Verdict};
use super::*;
use crate::client::NotChecked;
use crate::controls::{action_look, small_button, words_turn};
use crake_proto::check::Check;

/// A step's row, and who it was asked of.
const STEP_H: f32 = 24.;
const STEP_LINE: f32 = 20.;
/// Characters of an address that fit beside who was asked.
const ADDRESS_FITS: usize = 18;
/// Its fourth colon, counted from zero.
const HALF_WAY: usize = 3;
const WHO_W: f32 = 138.;
/// Above the first part, and above each after it.
const FIRST_TOP: f32 = 14.;
const NEXT_TOP: f32 = 12.;

/// What's in the field, and what came of checking it.
pub(super) struct Checking {
    pub field: Entity<InputState>,
    /// The field's text, last seen: a change clears the result.
    seen_text: String,
    came: CheckStage,
    /// The answer's own place: back at its top for each new one.
    pub scroll: ScrollHandle,
    _heard: Subscription,
}

enum CheckStage {
    /// Nothing checked yet, or the field says something else now.
    Unasked,
    Underway,
    NotChecked(NotChecked),
    Checked(Box<Checked>),
}

struct Checked {
    check: Check,
    at: jiff::Timestamp,
    copied: bool,
}

impl Checking {
    pub fn new(window: &mut Window, cx: &mut Context<Traffic>) -> Self {
        let field = cx.new(|cx| InputState::new(window, cx).placeholder("Any name or address"));
        let heard = cx.subscribe(&field, |this, _, event: &InputEvent, cx| match event {
            InputEvent::PressEnter { .. } => this.check(cx),
            InputEvent::Change => this.typed(cx),
            InputEvent::Focus | InputEvent::Blur => {}
        });
        Self {
            field,
            seen_text: String::new(),
            came: CheckStage::Unasked,
            scroll: ScrollHandle::new(),
            _heard: heard,
        }
    }

    /// Nobody typed or picked a host yet.
    pub fn is_empty(&self) -> bool {
        self.seen_text.is_empty()
    }

    /// What's under the field, named for the fade from one to the next.
    pub fn shows(&self) -> String {
        match &self.came {
            CheckStage::Unasked => "unasked".to_owned(),
            CheckStage::Underway => "underway".to_owned(),
            CheckStage::NotChecked(_) => "refused".to_owned(),
            CheckStage::Checked(checked) => format!("checked:{}", checked.at),
        }
    }

    /// What a check came to.
    #[cfg(test)]
    pub fn found(&self) -> Option<&crake_proto::check::Found> {
        match &self.came {
            CheckStage::Checked(checked) => Some(&checked.check.found),
            _ => None,
        }
    }

    pub fn is_unasked(&self) -> bool {
        matches!(self.came, CheckStage::Unasked)
    }
}

impl Traffic {
    /// Someone typed: what was found belongs to what the field said before.
    fn typed(&mut self, cx: &mut Context<Self>) {
        let text = self.checking.field.read(cx).value().trim().to_owned();
        if text == self.checking.seen_text {
            return;
        }
        self.checking.seen_text = text;
        self.checking.came = CheckStage::Unasked;
        self.inspection.unpick();
        cx.notify();
    }

    /// A host picked on the left goes in the field.
    pub(super) fn fill(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        self.checking.seen_text.clone_from(&text);
        self.checking.came = CheckStage::Unasked;
        self.checking
            .field
            .update(cx, |field, cx| field.set_value(text, window, cx));
        cx.notify();
    }

    fn check(&mut self, cx: &mut Context<Self>) {
        let text = self.checking.seen_text.clone();
        if text.is_empty() || matches!(self.checking.came, CheckStage::Underway) {
            return;
        }
        if self.model.read(cx).reachable == Some(false) {
            self.checking.came = CheckStage::NotChecked(NotChecked {
                message: "Crake\u{2019}s service isn\u{2019}t running, so it can\u{2019}t check."
                    .into(),
            });
            cx.notify();
            return;
        }
        self.checking.came = CheckStage::Underway;
        cx.notify();
        let (reply, answer) = async_channel::bounded(1);
        let asked = self.requests.try_send(Request::Check(text.clone(), reply));
        debug_assert!(asked.is_ok(), "the app listens while its windows are open");
        cx.spawn(async move |this, cx| {
            let answer = answer.recv().await.unwrap_or_else(|_| {
                Err(NotChecked {
                    message: "Crake\u{2019}s service stopped before it answered. Try again.".into(),
                })
            });
            this.update(cx, |this, cx| {
                // Changed meanwhile: the answer is to another question.
                let waited_for = this.checking.seen_text == text
                    && matches!(this.checking.came, CheckStage::Underway);
                if waited_for {
                    this.checking.scroll.set_offset(Default::default());
                    this.checking.came = stage(answer);
                    cx.notify();
                }
            })
        })
        .detach();
    }

    pub(super) fn check_field(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let field = div()
            .id("check-field")
            .flex_1()
            .min_w_0()
            .h(px(37.))
            .px(px(2.))
            .flex()
            .items_center()
            .border_1()
            .border_color(t.line_strong)
            .rounded(px(6.))
            .bg(t.panel)
            .font_family(fonts::MONO)
            .text_size(px(13.))
            .child(
                Input::new(&self.checking.field)
                    .appearance(false)
                    .text_size(px(13.)),
            )
            .test_support();
        let button = small_button("check", "Check", t.ink, None, t)
            .h(px(37.))
            .flex_none()
            .keys()
            .on_click(cx.listener(|this, _, _, cx| this.check(cx)))
            .test_support();
        div().flex().gap(px(8.)).child(field).child(button)
    }

    /// What came of the check, under the field.
    pub(super) fn check_result(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        match &self.checking.came {
            CheckStage::Unasked => div(),
            CheckStage::Underway => div().child(
                small("Checking\u{2026}", t.muted)
                    .id("check-underway")
                    .mt(px(10.))
                    .test_support(),
            ),
            CheckStage::NotChecked(why) => div().child(
                small(&why.message, t.muted)
                    .id("check-refused")
                    .mt(px(8.))
                    .text_color(t.danger)
                    .test_support(),
            ),
            CheckStage::Checked(checked) => self.checked(checked, t, cx),
        }
    }

    fn checked(&self, checked: &Checked, t: &Theme, cx: &mut Context<Self>) -> Div {
        let Checked { check, at, copied } = checked;
        let model = self.model.read(cx);
        let some_off = model
            .tunnels
            .iter()
            .any(|w| w.is() == crake_proto::TunnelState::Off);
        let Verdict {
            sentence,
            advice_text,
            to_send,
        } = words::verdict(check, some_off);
        let browsers = words::browsers(&model.own_dns_browsers, &check.because);
        let aside = check.aside.then(|| {
            div()
                .child(bold(words::ASIDE).mt(px(FIRST_TOP)))
                .child(small(words::ASIDE_WHY, t.muted))
        });
        let top = if check.aside { NEXT_TOP } else { FIRST_TOP };
        let result = div()
            .id("checked")
            .children(aside)
            .when(!check.asked.is_empty(), |d| {
                d.child(head("Finding its address", top))
                    .children(
                        check
                            .asked
                            .iter()
                            .map(|q| step(words::question(q), t.muted)),
                    )
                    .children(words::because(check).map(|why| small(&why, t.muted).mt(px(0.))))
            })
            .when(!check.tried.is_empty(), |d| {
                let top = if check.asked.is_empty() {
                    top
                } else {
                    NEXT_TOP
                };
                d.child(head("Reaching it", top)).children(
                    check
                        .tried
                        .iter()
                        .map(|tried| step(words::tried(tried, check.port), t.muted)),
                )
            })
            .child(bold(&sentence))
            .children(advice_text.map(|advice| small(&advice, t.muted)))
            .children(to_send.then(|| copy(*copied, t.ink, cx)))
            .children(browsers.map(|who| small(&who, t.muted)))
            .child(small(
                &format!("Checked at {}. Nothing was changed.", clock(*at, "%H:%M")),
                t.muted,
            ))
            .test_support();
        div().child(result)
    }

    fn copy_result(&mut self, cx: &mut Context<Self>) {
        let CheckStage::Checked(checked) = &mut self.checking.came else {
            return;
        };
        let at = clock(checked.at, "%-d %B %Y at %H:%M");
        let text = words::copied(&checked.check, &at);
        checked.copied = true;
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        cx.notify();
    }
}

/// The time on this computer's clock, in this format.
fn clock(at: jiff::Timestamp, format: &'static str) -> String {
    at.to_zoned_datetime(jiff::tz::TimeZone::system())
        .strftime(format)
        .to_string()
}

fn stage(answer: Result<Check, NotChecked>) -> CheckStage {
    match answer {
        Ok(check) => CheckStage::Checked(Box::new(Checked {
            check,
            at: jiff::Timestamp::now(),
            copied: false,
        })),
        Err(why) => CheckStage::NotChecked(why),
    }
}

fn copy(copied: bool, ink: gpui_kit::Rgba, cx: &mut Context<Traffic>) -> Div {
    let words = crate::controls::Words {
        off: "Copy this result".into(),
        on: "Copied".into(),
    };
    div().mt(px(8.)).flex().child(
        action_look("copy-check", ink)
            .child(words_turn(copied, words))
            .keys()
            .on_click(cx.listener(|this, _, _, cx| this.copy_result(cx)))
            .test_support(),
    )
}

fn step(row: words::Row, muted: gpui_kit::Rgba) -> Div {
    let came = match row.came {
        Came::Address(text) => address(&text).flex_1().min_w_0(),
        Came::Wording(wording) => div().flex_1().min_w_0().child(wording),
    };
    // A long tunnel's name or an IPv6 address takes another line.
    div()
        .flex()
        .gap(px(8.))
        .py(px((STEP_H - STEP_LINE) / 2.))
        .text_size(px(13.))
        .line_height(px(STEP_LINE))
        .child(div().w(px(WHO_W - 8.)).flex_none().child(row.who_label))
        .child(came)
        .child(div().flex_none().text_color(muted).child(row.took_label))
}

/// An address on one line; a long IPv6 one on two, broken after its fourth
/// colon, never within a group.
fn address(text: &str) -> Div {
    let set = div().font_family(fonts::MONO);
    let fourth_colon = text.match_indices(':').nth(HALF_WAY);
    match fourth_colon {
        Some((at, _)) if text.len() > ADDRESS_FITS => {
            let (network, rest) = text.split_at(at + 1);
            set.text_size(px(12.))
                .child(div().child(network.to_owned()))
                .child(div().child(rest.to_owned()))
        }
        _ => set.child(text.to_owned()),
    }
}

fn head(title: &'static str, top: f32) -> Div {
    div()
        .mt(px(top))
        .mb(px(2.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(13.))
        .child(title)
}

fn bold(sentence: &str) -> Div {
    div()
        .mt(px(10.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(sentence.to_owned())
}

pub(super) fn small(sentence: &str, muted: gpui_kit::Rgba) -> Div {
    div()
        .mt(px(4.))
        .text_size(px(13.))
        .line_height(px(19.))
        .text_color(muted)
        .child(sentence.to_owned())
}
