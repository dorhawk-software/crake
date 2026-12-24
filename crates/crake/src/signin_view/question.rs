//! Sign-in: a question from the gateway or openconnect, and its answer.

use super::widgets::asks_for;
use super::*;

impl SignIn {
    pub(super) fn question(
        &self,
        prompt: &Prompt,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        use gpui_kit::Focusable;
        let focused = self.field.read(cx).focus_handle(cx).is_focused(window);
        let display = &self.spec.display;
        let mut body = div().flex().flex_col();
        match &prompt.ask {
            Ask::TrustServer {
                fingerprint,
                about,
                trusted_on,
            } => {
                return self.trust_question(
                    (
                        fingerprint.as_deref(),
                        about.as_deref(),
                        trusted_on.as_deref(),
                    ),
                    t,
                    cx,
                );
            }
            #[cfg(unix)]
            Ask::OpenPage(asked) => return self.page_question(asked, t, cx),
            Ask::Choice(options) => {
                body = body
                    .child(title(match asks_for(&prompt.label) {
                        Some(what) => format!("{display} asks for {what}"),
                        None => format!("{display} asks: {}", prompt.label),
                    }))
                    .when_some(prompt.words.clone(), |b, w| {
                        b.child(para(
                            format!("The gateway\u{2019}s own words: \u{201c}{w}\u{201d}"),
                            t.muted,
                        ))
                    });
                return self.choices(body, options, t, cx);
            }
            Ask::CertificatePassword { retry, kept, .. } => {
                // A password that didn't open it says so in ink, as a
                // refused one does.
                let (said, colour) = match (retry, kept) {
                    (true, true) => (
                        "The password in your keyring didn\u{2019}t open it. Type it again.".into(),
                        t.ink,
                    ),
                    (true, false) => (
                        "That password didn\u{2019}t open it. Type it again.".into(),
                        t.ink,
                    ),
                    _ => (
                        format!(
                            "{display} signs you in with a certificate. Its password opens it."
                        ),
                        t.muted,
                    ),
                };
                body = body
                    .child(title("Unlock your certificate".into()))
                    .child(para(said, colour));
            }
            // A container's client Crake doesn't know: its words, as it
            // wrote them (another-machine-sign-in.html, "raw").
            // A question Crake recognises, under them, in its own words
            // (client-asks.html, A).
            #[cfg(unix)]
            Ask::Client { asked, words } => {
                body = body.child(title(format!("Sign in to {display}")));
                if let Some(said) = self.client_words(words, t, window, cx) {
                    body = body
                        .child(para(
                            "Crake doesn\u{2019}t know this client. Its own words:".into(),
                            t.muted,
                        ))
                        .child(said);
                }
                if let Some(own) = self.client_asks(asked, t, cx) {
                    return body.child(own);
                }
            }
            Ask::Secret if prompt.label.eq_ignore_ascii_case("password") => {
                body = body
                    .child(title(format!("Sign in to {display}")))
                    .child(
                        div()
                            .mt(px(8.))
                            .flex()
                            .flex_wrap()
                            .gap_x(px(4.))
                            .child("For")
                            .child(
                                div()
                                    .pt(px(1.))
                                    .min_w_0()
                                    .font_family(fonts::MONO)
                                    .text_size(px(13.))
                                    .child(crate::theme::breakable(&self.spec.gateway)),
                            ),
                    )
                    .when_some(prompt.words.clone(), |d, words| {
                        d.child(para(words, t.muted).text_size(px(13.)))
                    })
                    .when(prompt.refused, |d| {
                        d.child(para(
                            format!("{display} didn’t accept that password. Try a new one."),
                            t.danger,
                        ))
                    })
                    .when(!self.spec.user.is_empty(), |d| {
                        d.child(field_label("Username")).child(
                            div()
                                .id("configured-user")
                                .min_h(px(40.))
                                .py(px(9.))
                                .px(px(12.))
                                .rounded(px(6.))
                                .border_1()
                                .border_color(t.line_strong)
                                .font_family(fonts::MONO)
                                .text_size(px(13.))
                                .child(crate::theme::breakable(&self.spec.user))
                                .test_support(),
                        )
                    });
            }
            Ask::Secret | Ask::Text => {
                body = body
                    .child(title(format!(
                        "{display} asks for {}",
                        asks_for(&prompt.label)
                            .map_or_else(|| lower_first(&prompt.label), str::to_owned)
                    )))
                    // Asked again (OpenVPN): the gateway refused the last one.
                    .when(prompt.refused && !is_code(prompt), |b| {
                        b.child(
                            para(
                                format!(
                                    "{display} didn\u{2019}t accept that username or password."
                                ),
                                t.ink,
                            )
                            .font_weight(FontWeight::SEMIBOLD),
                        )
                    })
                    .when_some(prompt.words.clone(), |b, w| {
                        b.child(
                            para(
                                format!("The gateway\u{2019}s own words: \u{201c}{w}\u{201d}"),
                                t.muted,
                            )
                            .text_size(px(13.))
                            .line_height(px(19.)),
                        )
                    });
            }
        }
        body = body.child(field_label(&prompt.label).when(
            super::client::secret(&prompt.ask)
                && !is_code(prompt)
                && (!prompt.refused || !self.field.read(cx).value().is_empty()),
            |d| d.child(self.show_word(t, cx)),
        ));
        body = if super::code::six_digits(prompt) {
            body.child(self.code_boxes(t, window, cx))
        } else {
            body.child(self.answer_field(&prompt.ask, focused, t))
        };
        if prompt.refused && is_code(prompt) {
            body = body.child(para(
                format!("{display} didn’t accept that code. Try a new\u{a0}one."),
                t.danger,
            ));
        }
        let body = self.keep_options(body, prompt, t, cx);
        self.reply_buttons(body, prompt, t, cx)
    }

    fn keep_options(
        &self,
        mut body: Div,
        prompt: &Prompt,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        // Every password says whether it's kept (it was kept without a word
        // but a certificate's; design/proposals/ipsec-tunnel.html, 5); a
        // one-time code is never kept.
        if matches!(prompt.ask, Ask::CertificatePassword { .. })
            || crate::signin::asks_password(prompt)
        {
            body = body.child(
                checkbox(
                    "remember",
                    self.remember,
                    "Remember the password in your keyring",
                    t,
                )
                .mt(px(12.))
                .keys()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.remember = !this.remember;
                    cx.notify();
                }))
                .test_support(),
            );
        }
        if let Ask::CertificatePassword {
            from_file: Some(path),
            ..
        } = &prompt.ask
        {
            {
                let home = std::env::var("HOME").unwrap_or_default();
                let shown = path.display().to_string().replacen(&home, "~", 1);
                body = body.child(
                    checkbox("keep", self.keep_certificate, "Keep a copy of the certificate in your keyring", t)
                        .mt(px(8.))
                        .keys()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.keep_certificate = !this.keep_certificate;
                            cx.notify();
                        })).test_support(),
                )
                .when(self.keep_certificate, |b| {
                    b.child(
                        div()
                            .ml(px(28.))
                            .mt(px(2.))
                            .text_size(px(13.))
                            .text_color(t.muted)
                            .child("Crake keeps its own encrypted copy, so this file can then be deleted:")
                            .child(div().font_family(fonts::MONO).text_size(px(12.)).child(shown)),
                    )
                });
            }
        }
        body
    }

    fn reply_buttons(&self, body: Div, prompt: &Prompt, t: &Theme, cx: &mut Context<Self>) -> Div {
        // Typed yourself: the way back to Crake's answers.
        #[cfg(unix)]
        let body = body.when(self.typed, |b| {
            b.child(crate::motion::arrives(
                "typed-answer",
                self.with_buttons(t, cx),
            ))
        });
        let enabled = self.can_answer(prompt, cx);
        body.child(
            buttons()
                .child(
                    button(
                        "continue",
                        "Continue",
                        if enabled {
                            Look::Primary
                        } else {
                            Look::Disabled
                        },
                        t,
                    )
                    .when(enabled, |b| {
                        b.keys()
                            .on_click(cx.listener(|this, _, _, cx| this.answer(cx)))
                    })
                    .test_support(),
                )
                .child(
                    button("cancel", "Don\u{2019}t connect", Look::Quiet, t)
                        .keys()
                        .on_click(cx.listener(|this, _, _, cx| this.cancel(cx)))
                        .test_support(),
                ),
        )
    }

    pub(super) fn can_answer(&self, prompt: &Prompt, cx: &Context<Self>) -> bool {
        if code::six_digits(prompt) {
            return self.code.read(cx).value().len() == code::DIGITS;
        }
        if matches!(prompt.ask, Ask::Text | Ask::Secret) {
            return !self.field.read(cx).value().is_empty();
        }
        true
    }

    /// The one field an answer is typed in.
    fn answer_field(&self, ask: &Ask, focused: bool, t: &Theme) -> Div {
        div()
            .h(px(40.))
            // The input pads itself: 12 px of it at the left.
            .pr(px(12.))
            .flex()
            .items_center()
            // As in the design: 1 px line, 2 px teal while typing in it.
            .when(focused, |b| b.border_2().border_color(t.accent))
            .when(!focused, |b| b.border_1().border_color(t.line_strong))
            .rounded(px(6.))
            // A client's answer is typed as in its terminal.
            .when(super::client::typed_as_in_a_terminal(ask), |b| {
                b.font_family(fonts::MONO)
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .font_family(fonts::MONO)
                    .child(Input::new(&self.field).appearance(false).text_size(px(13.))),
            )
    }

    /// The gateway's choices, and the way out.
    fn choices(&self, body: Div, options: &[String], t: &Theme, cx: &mut Context<Self>) -> Div {
        let mut list = choice_block();
        for (i, option) in options.iter().enumerate() {
            let o = option.clone();
            list = list.child(
                choice_row(i, i + 1 == options.len(), option.clone(), t)
                    .on_click(cx.listener(move |this, _, _, cx| this.reply(o.clone(), cx)))
                    .test_support(),
            );
        }
        body.child(list).child(
            buttons().child(
                button("cancel", "Don\u{2019}t connect", Look::Quiet, t)
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| this.cancel(cx)))
                    .test_support(),
            ),
        )
    }

    /// "Show" or "Hide" at a password field's end: a word, as every button.
    fn show_word(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        use crate::motion::HoverExt as _;
        div()
            .id("show")
            .feedback()
            .timed(widgets::HOVER_TIME)
            .flex_none()
            .text_size(px(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .ink(t.ink, t.accent)
            .underline()
            .cursor_pointer()
            .child(if self.shown { "Hide" } else { "Show" })
            .on_mouse_down(gpui_kit::MouseButton::Left, keep_press)
            .keys()
            .on_click(cx.listener(|this, _, window, cx| {
                this.shown = !this.shown;
                let masked = !this.shown;
                this.field
                    .update(cx, |f, cx| f.set_masked(masked, window, cx));
                cx.notify();
            }))
            .test_support()
    }

    /// The gateway's certificate, no authority here vouching for it: trust
    /// it? (`fingerprint`, `about` whose it is, `trusted_on` the day the
    /// one it replaces was trusted.)
    fn trust_question(
        &self,
        (fingerprint, about, trusted_on): (Option<&str>, Option<&str>, Option<&str>),
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let display = &self.spec.display;
        // A certificate that changed since it was trusted says so
        // (design/proposals/ipsec-certificates.html, 3).
        let why = match trusted_on {
            Some(day) => format!(
                "It shows a different certificate from the one you trusted on {day}. Trust it only if your IT says it was renewed."
            ),
            None => "Its certificate isn\u{2019}t signed by an authority this computer knows. Trust it only if your IT says this is the right one."
                .into(),
        };
        div()
            .flex()
            .flex_col()
            .child(title(format!(
                "Crake can\u{2019}t vouch for {display}\u{2019}s gateway"
            )))
            .child(para(why, t.ink))
            .when_some(about, |b, a| b.child(para(a.to_owned(), t.ink).mt(px(12.))))
            .when_some(fingerprint, |b, f| {
                b.child(
                    div()
                        .mt(px(16.))
                        .py(px(12.))
                        .px(px(12.))
                        .rounded(px(8.))
                        .bg(t.surface)
                        .font_family(fonts::MONO)
                        .text_size(px(13.))
                        .text_color(t.ink)
                        .child(crate::theme::breakable(&self.spec.gateway))
                        .child(
                            div()
                                .mt(px(8.))
                                .text_size(px(12.))
                                .line_height(px(18.))
                                .child(fingerprint_lines(f)),
                        ),
                )
            })
            .child(
                // Both quiet, as the board draws them: neither is urged.
                buttons()
                    .child(
                        button("yes", "Trust it", Look::Quiet, t)
                            .keys()
                            .on_click(cx.listener(|this, _, _, cx| this.reply("yes".into(), cx)))
                            .test_support(),
                    )
                    .child(
                        button("no", "Don\u{2019}t connect", Look::Quiet, t)
                            .track_focus(&self.dont_connect)
                            .keys()
                            .on_click(cx.listener(|this, _, _, cx| this.reply("no".into(), cx)))
                            .test_support(),
                    ),
            )
    }
}

pub(super) fn is_code(prompt: &Prompt) -> bool {
    code::six_digits(prompt) || asks_for(&prompt.label) == Some("a code")
}

fn field_label(text: &str) -> Div {
    div()
        .mt(px(16.))
        .mb(px(6.))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .flex()
        .items_center()
        .justify_between()
        .child(text.to_owned())
}

fn fingerprint_lines(f: &str) -> String {
    const PER_LINE: usize = 8;
    let parts: Vec<_> = f.split_inclusive(':').collect();
    parts
        .chunks(PER_LINE)
        .map(|row| crate::theme::breakable(&row.concat()))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A choice's block: its rows, each answering at once.
pub(super) fn choice_block() -> Div {
    div().flex().flex_col().gap(px(2.)).mt(px(14.))
}

/// A row of a choice's block, the `i`th, `last` or not.
pub(super) fn choice_row(i: usize, last: bool, label: String, t: &Theme) -> crate::motion::Hover {
    use crate::motion::HoverExt as _;
    div()
        .id(("choice", i))
        .min_h(px(44.))
        .py(px(8.))
        .px(px(14.))
        .flex()
        .items_center()
        .bg(t.surface)
        // GPUI clips square: the block's corners are its first and last
        // rows' own.
        .when(i == 0, |r| r.rounded_t(px(8.)))
        .when(last, |r| r.rounded_b(px(8.)))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .feedback()
        .fill(t.surface, t.line)
        .child(label)
        .on_mouse_down(gpui_kit::MouseButton::Left, keep_press)
        .keys()
}
