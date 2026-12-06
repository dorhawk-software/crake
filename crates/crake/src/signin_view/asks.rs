//! A container client's question Crake recognises (`link::asked`), asked
//! in Crake's own words under the client's (design/proposals/
//! client-asks.html, A, chosen 2026-12-06). The question's own line
//! leaves the box: a username or a secret names the field; a yes-or-no
//! question is quoted over Answer yes and Answer no; openconnect's
//! certificate question becomes Trust it this time, with Show the
//! certificate. "Type the answer yourself" asks it as the client wrote
//! it. Until then every question was "Your answer" under the client's
//! words, the user's walk (2026-12-06) finding the question hard to see.

use super::question::{choice_block, choice_row};
use super::widgets::{Look, button, buttons, keep_press, para};
use super::*;
use crate::link::asked::{Answer, Asked, YesNo};

/// What openconnect is sent to print the certificate and ask again:
/// anything but yes or no.
const VIEW: &str = "view";

impl SignIn {
    /// The question's own part under the client's words: Crake's sentence
    /// and its answers. None when a field answers it (a username, a
    /// secret, anything else, or typed yourself).
    pub(super) fn client_asks(
        &self,
        asked: &Asked,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if self.typed {
            return None;
        }
        match asked {
            Asked::Certificate => Some(self.certificate(t, cx)),
            Asked::YesNo(question) => Some(self.yes_no(question, t, cx)),
            _ => None,
        }
    }

    /// The client's question stays in its words' box, in bold: one Crake
    /// doesn't recognise, or one typed yourself.
    pub(super) fn question_in_the_box(&self) -> bool {
        let recognised = matches!(
            &self.stage,
            Stage::Asking(Prompt { ask: Ask::Client { asked, .. }, .. }) if *asked != Asked::Other
        );
        self.typed || !recognised
    }

    /// Where the keyboard starts at a question Crake asks in its words:
    /// Don't connect at the certificate, for a look first; a yes-or-no
    /// question's default answer, or neither. False for a field's.
    pub(super) fn focus_asked(
        &self,
        ask: &Ask,
        window: &mut Window,
        cx: &mut gpui_kit::App,
    ) -> bool {
        let Ask::Client { asked, .. } = ask else {
            return false;
        };
        match asked {
            Asked::Certificate => window.focus(&self.dont_connect, cx),
            Asked::YesNo(YesNo {
                default: Some(_), ..
            }) => window.focus(&self.default_answer, cx),
            Asked::YesNo(_) => window.focus(&self.focus, cx),
            _ => return false,
        }
        true
    }

    /// openconnect's certificate question, in Crake's words.
    fn certificate(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .child(asks("Trust the gateway\u{2019}s certificate?".into(), t.ink))
            .child(para(
                "The client couldn\u{2019}t verify it. Trust it only if your IT says this is the right one."
                    .into(),
                t.ink,
            ))
            .child(
                actions()
                    .child(
                        small_action(Small::ShowCertificate, t)
                            .on_click(cx.listener(|this, _, _, cx| this.reply(VIEW.into(), cx)))
                            .test_support(),
                    )
                    .child(self.type_it(t, cx)),
            )
            .child(
                // Both quiet, as Crake's own trust card: neither is urged.
                // openconnect's yes lasts this connection only.
                buttons()
                    .child(
                        button("yes", "Trust it this time", Look::Quiet, t)
                            .keys()
                            .on_click(cx.listener(|this, _, _, cx| this.reply("yes".into(), cx)))
                            .test_support(),
                    )
                    .child(self.dont_connect_button(t, cx)),
            )
    }

    /// A yes-or-no question, quoted, over one block of its two answers.
    fn yes_no(&self, question: &YesNo, t: &Theme, cx: &mut Context<Self>) -> Div {
        let form = question.form;
        let mut block = choice_block();
        for (i, answer) in [Answer::Yes, Answer::No].into_iter().enumerate() {
            let label = match answer {
                Answer::Yes => "Answer yes",
                Answer::No => "Answer no",
            };
            let row = choice_row(i, answer == Answer::No, label.into(), t)
                .when(question.default == Some(answer), |r| {
                    r.track_focus(&self.default_answer)
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.reply(form.sends(answer).into(), cx);
                }))
                .test_support();
            block = block.child(row);
        }
        div()
            .flex()
            .flex_col()
            .child(asks(
                format!(
                    "{} asks: \u{201c}{}\u{201d}",
                    self.spec.display, question.question
                ),
                t.ink,
            ))
            .child(block)
            .child(
                para(
                    "Answer no is the client\u{2019}s no. Don\u{2019}t connect ends the sign-in."
                        .into(),
                    t.muted,
                )
                .mt(px(8.))
                .text_size(px(13.)),
            )
            .child(actions().child(self.type_it(t, cx)))
            .child(buttons().child(self.dont_connect_button(t, cx)))
    }

    /// The way to the field, the question as the client wrote it.
    fn type_it(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        small_action(Small::TypeIt, t)
            .on_click(cx.listener(|this, _, window, cx| {
                this.typed = true;
                this.field.update(cx, |f, cx| f.focus(window, cx));
                cx.notify();
            }))
            .test_support()
    }

    /// The way back from the field to Crake's answers.
    pub(super) fn with_buttons(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        actions().child(
            small_action(Small::WithButtons, t)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.typed = false;
                    if let Stage::Asking(prompt) = &this.stage {
                        let ask = prompt.ask.clone();
                        this.focus_asked(&ask, window, cx);
                    }
                    cx.notify();
                }))
                .test_support(),
        )
    }

    /// Don't connect: the sign-in ends, the client with it.
    fn dont_connect_button(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        button("cancel", "Don\u{2019}t connect", Look::Quiet, t)
            .track_focus(&self.dont_connect)
            .keys()
            .on_click(cx.listener(|this, _, _, cx| this.cancel(cx)))
    }
}

/// Crake's sentence asking the client's question.
fn asks(text: String, ink: gpui_kit::Rgba) -> Div {
    para(text, ink)
        .mt(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
}

/// Small actions, one under another, above the buttons.
fn actions() -> Div {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.))
        .mt(px(14.))
}

/// The small actions at a question Crake asks in its own words.
#[derive(Clone, Copy)]
enum Small {
    ShowCertificate,
    TypeIt,
    WithButtons,
}

impl Small {
    fn id(self) -> gpui_kit::ElementId {
        gpui_kit::ElementId::from(match self {
            Self::ShowCertificate => "show-certificate",
            Self::TypeIt => "type-it",
            Self::WithButtons => "with-buttons",
        })
    }

    fn label(self) -> &'static str {
        match self {
            Self::ShowCertificate => "Show the certificate",
            Self::TypeIt => "Type the answer yourself",
            Self::WithButtons => "Answer with the buttons",
        }
    }
}

/// A small action: its press its own (the card's drag doesn't take it).
fn small_action(small: Small, t: &Theme) -> Stateful<Div> {
    crate::controls::action(small.id(), small.label(), t)
        .on_mouse_down(gpui_kit::MouseButton::Left, keep_press)
        .keys()
}
