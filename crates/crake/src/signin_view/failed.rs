//! "When it can't connect" (design/screens/sign-in.html): what happened,
//! where it stopped (the steps, or the checks of a gateway that didn't
//! answer), Copy for helpdesk, Close and Try again.

use super::checks::{CheckRow, Mark};
use super::*;

impl SignIn {
    pub(super) fn failed(
        &mut self,
        reason: &str,
        at: usize,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let no_certificate = crate::signin::certificate::none_kept(reason);
        let card = match client::failure(&self.spec, reason, at, self.client_said.as_deref()) {
            Some(client) => client_failed(client, t),
            None => self.what_failed(reason, at, t, cx),
        };
        card.child(self.helpdesk_row(t, cx)).child(
            buttons()
                .child(if reason.starts_with(crake_proto::trouble::KEY_MISMATCH) {
                    // A key the gateway turns down only IT can fix:
                    // trying again can't help, changing it can
                    // (design/proposals/ipsec-tunnel.html).
                    button("change-key", "Change the key\u{2026}", Look::Primary, t)
                        .keys()
                        .on_click(cx.listener(|this, _, _, cx| this.change_key(cx)))
                        .test_support()
                } else if no_certificate {
                    // Nothing to try again with until one is chosen.
                    button(
                        "choose-certificate",
                        "Choose the certificate\u{2026}",
                        Look::Primary,
                        t,
                    )
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| this.change_key(cx)))
                    .test_support()
                } else {
                    button("retry", "Try again", Look::Primary, t)
                        .keys()
                        .on_click(cx.listener(|this, _, window, cx| this.retry(window, cx)))
                        .test_support()
                })
                .child(
                    button("close", "Close", Look::Quiet, t)
                        .keys()
                        .on_click(cx.listener(|this, _, _, cx| this.cancel(cx)))
                        .test_support(),
                ),
        )
    }

    /// Copy for helpdesk, and "Copied" beside it for a while: the buttons'
    /// row has room for two (design/proposals/signin-error-buttons.html, A).
    fn helpdesk_row(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        div()
            .mt(px(12.))
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(px(13.))
            .child(
                button("helpdesk", "Copy for helpdesk", Look::Quiet, t)
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| this.copy_for_helpdesk(cx)))
                    .test_support(),
            )
            .when(self.copied.is_some_and(|c| c.elapsed() < COPIED_FOR), |d| {
                d.child(crate::controls::copied(t))
            })
    }

    /// What happened and where it stopped, for a gateway's sign-in.
    // practices-allow types: the reason and the step, as Stage::Failed holds them
    fn what_failed(&self, reason: &str, at: usize, t: &Theme, cx: &Context<Self>) -> Div {
        let why = explain(reason, at, &self.spec);
        let card = div().child(title(why.title));
        match self.checks.clone() {
            // The checks say it in Crake's words; openconnect's own are in
            // the helpdesk copy.
            Some(checks) => card
                .child(para(checks.sentence(&self.spec), t.ink))
                .child(check_list(checks.rows(&self.spec.gateway), t))
                .children(self.others_line(t.muted, cx)),
            None => card
                .child(para(why.sentence, t.ink))
                .child(steps(at, Some((at, why.row)), None, &self.spec, t))
                // openconnect's (or openvpn3's) own words, for whoever helps.
                .children((!crate::signin::certificate::none_kept(reason)).then(|| {
                    own_words(format!("{} said: {reason}", self.spec.program()), t.muted)
                })),
        }
    }

    /// "Other tunnels are unaffected. ACME is still connected.", while
    /// another tunnel is up.
    fn others_line(&self, muted: gpui_kit::Rgba, cx: &Context<Self>) -> Option<Div> {
        let up: Vec<String> = self
            .model
            .read(cx)
            .tunnels
            .iter()
            .filter(|x| x.name != self.spec.tunnel && x.state == "connected")
            .map(|x| x.display.clone())
            .collect();
        let verb = match up.len() {
            0 => return None,
            1 => "is",
            _ => "are",
        };
        Some(
            div()
                .mt(px(12.))
                .text_size(px(13.))
                .text_color(muted)
                .child(format!(
                    "Other tunnels are unaffected. {} {verb} still connected.",
                    crate::browser_dns::and_list(&up)
                )),
        )
    }
}

/// A container's client that couldn't connect (another-machine-sign-in.html,
/// "fail"): the container's name in mono, the client's own words below.
fn client_failed(client: client::ClientFailure, t: &Theme) -> Div {
    div()
        .child(title(client.title))
        .child(
            div()
                .mt(px(6.))
                .line_height(px(21.))
                .child(crate::said::said(&client.sentence).about(&client.container.0)),
        )
        .child(check_list(client.rows, t))
        .children(client.said_line.map(|line| own_words(line, t.muted)))
}

/// What the program or the client said, small and muted, for whoever helps.
fn own_words(line: String, muted: gpui_kit::Rgba) -> Div {
    div()
        .mt(px(12.))
        .text_size(px(13.))
        .text_color(muted)
        .child(line)
}

/// The checks, as the steps are drawn: done (a plain check, ink), failed
/// (a red cross, bold), under way (dots, bold); machine facts in mono.
fn check_list(rows: Vec<CheckRow>, t: &Theme) -> Div {
    let mut list = said(t);
    for (i, r) in rows.into_iter().enumerate() {
        let (mark, color) = match r.mark {
            Mark::Done => ("crake/check.svg", t.ink),
            Mark::Failed => ("crake/cross.svg", t.danger),
            Mark::UnderWay => ("crake/dots.svg", t.ink),
        };
        list =
            list.child(
                said_row(i, Some(mark), color, t)
                    .when(r.mark != Mark::Done, |d| {
                        d.font_weight(FontWeight::SEMIBOLD)
                    })
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(4.))
                            .child(r.words)
                            .children(r.fact.map(|f| {
                                div().font_family(fonts::MONO).text_size(px(13.)).child(f)
                            })),
                    ),
            );
    }
    list
}
