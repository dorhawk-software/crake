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
            px(148.),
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
            div()
                .py(px(16.))
                .border_t_1()
                .border_color(t.line)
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
                self.title(Titled::ClearLog, t, cx),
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
        group()
                    .child(row(
                        self.title(Titled::HideNames, t, cx),
                        Some("Leaves out the hosts you reached. Reports still show the addresses of this computer, its router and its VPNs."),
                        toggle("hide-hosts", hide, t)
                            .map(|b|self.focus_match(Titled::HideNames,b))
                            .keys()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.follow(Titled::HideNames);
                                Self::pref(cx, |p| p.hide_hosts = !hide);
                            }))
                            .test_support(),
                        false,
                        t,
                    ))
                    .child(row(self.title(Titled::KeepLog,t,cx),Some("“Don’t keep a log” keeps only the current session in memory."),keep,true,t))
                    .child(clear)
                    .child(div().border_t_1().border_color(t.line).py(px(16.))
                        .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child("What stays on this machine"))
                        .child(sub("Crake keeps its decisions here. Your gateways see what passes through them, as with any VPN.",t))
                        .child(div().mt(px(4.)).font_family(fonts::MONO).text_size(px(13.)).text_color(t.muted).child(crake_proto::LOG_PATH)))
    }
}
