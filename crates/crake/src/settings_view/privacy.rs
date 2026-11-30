//! Settings, Privacy & log: retention, hiding hosts in what's shared,
//! clearing the log.

use super::*;

impl Settings {
    pub(super) fn privacy(
        &self,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let hide = cx.global::<Prefs>().hide_hosts;
        let keep = select(
            self,
            "keep",
            px(142.),
            &[
                ("1", "1 day"),
                ("7", "7 days"),
                ("30", "30 days"),
                ("never", "Don\u{2019}t keep a log"),
            ],
            model.setting("log_days"),
            t,
            cx,
            |this, value, _| this.set("log_days", value),
        );
        let clear = if self.confirm_clear {
            asked(t)
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Clear the log?"),
                )
                .child(sub("Learned hosts stay. Only the history goes.", t))
                .child(
                    div()
                        .mt(px(12.))
                        .flex()
                        .gap(px(8.))
                        .child(
                            small_button("cancel-clear", "Keep it", t.ink, None, t)
                                .keys()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.confirm_clear = false;
                                    cx.notify();
                                }))
                                .test_support(),
                        )
                        .child(
                            small_button("clear", "Clear log", t.danger, None, t)
                                .keys()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.requests.send_blocking(Request::ClearLog).ok();
                                    this.confirm_clear = false;
                                    cx.notify();
                                }))
                                .test_support(),
                        ),
                )
                .into_any_element()
        } else {
            row(
                self.title("Clear the log", t, cx),
                Some("Learned hosts stay. Only the history goes."),
                // Red only when it's armed: pointed at, or in the question.
                small_button("clear-log", "Clear log\u{2026}", t.ink, Some(t.danger), t)
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.confirm_clear = true;
                        cx.notify();
                    }))
                    .test_support(),
                true,
                t,
            )
            .into_any_element()
        };
        let keep_title = self.title("Keep the log for", t, cx);
        div()
            .child(
                div()
                    .mt(px(14.))
                    .py(px(12.))
                    .px(px(14.))
                    .rounded(px(8.))
                    // A statement, not a decision: surface, no icon.
                    .bg(t.surface)
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Everything Crake decides stays on this machine."),
                    )
                    .child(sub(
                        "It sends nothing to anyone, including the people who make it. Your tunnels\u{2019} gateways see what passes through them, as with any VPN.",
                        t,
                    )),
            )
            .child(
                group()
                    .mt(px(4.))
                    .child(
                        div()
                            .py(px(16.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(16.))
                                    .child(
                                        div().flex_1().child(keep_title.line).child(
                                            div()
                                                .mt(px(2.))
                                                .font_family(fonts::MONO)
                                                .text_size(px(13.))
                                                .text_color(t.muted)
                                                .child(crake_proto::LOG_PATH),
                                        ),
                                    )
                                    .child(keep),
                            )
                            .children(keep_title.card),
                    )
                    .child(row(
                        self.title("Hide names and addresses when sharing", t, cx),
                        Some("Copy for helpdesk and reports leave out the hosts you reached."),
                        toggle("hide-hosts", hide, t)
                            .on_click(cx.listener(move |_, _, _, cx| {
                                Self::pref(cx, |p| p.hide_hosts = !hide);
                            }))
                            .test_support(),
                        true,
                        t,
                    ))
                    .child(clear),
            )
    }
}
