//! Settings, Learning: how long to wait, when two tunnels answer, forget
//! after, the never list.

use super::*;

impl Settings {
    pub(super) fn learning(
        &self,
        model: &Model,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let _ = window;
        // Wait for a direct answer: 1, 2, 3 or 5 s.
        let wait = model.setting("probe_wait_secs").to_owned();
        let values = ["1", "2", "3", "5"];
        let chosen = values.iter().position(|v| *v == wait);
        let mut waits = div().flex().mt(px(10.));
        for (i, n) in values.into_iter().enumerate() {
            waits = waits.child(
                crate::controls::segment(("wait", i), i, values.len(), chosen, px(36.), t)
                    .min_w(px(56.))
                    .px(px(12.))
                    .font_family(fonts::MONO)
                    .text_size(px(13.))
                    .child(format!("{n} s"))
                    .keys()
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.set("probe_wait_secs", n.to_owned());
                    }))
                    .test_support(),
            );
        }

        let both = select(
            self,
            "both",
            px(170.),
            &[
                ("ask", "Ask me"),
                ("faster", "Use the faster one"),
                ("first", "Use the first in order"),
            ],
            model.setting("both"),
            t,
            cx,
            |this, value, _| this.set("both", value),
        );
        let forget = select(
            self,
            "forget",
            px(120.),
            &[
                ("1", "1 day"),
                ("7", "7 days"),
                ("30", "30 days"),
                ("never", "Never"),
            ],
            model.setting("forget_after_days"),
            t,
            cx,
            |this, value, _| this.set("forget_after_days", value),
        );

        // Never send through a tunnel: chips, Add.
        let never = model.setting_list("never");
        let mut chips = div().flex().flex_wrap().gap(px(8.)).mt(px(12.));
        for (i, item) in never.iter().enumerate() {
            let rest: Vec<String> = never
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, v)| v.clone())
                .collect();
            chips = chips.child(
                div()
                    .h(px(30.))
                    .pl(px(10.))
                    .pr(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .bg(t.surface)
                    .rounded(px(6.))
                    .font_family(fonts::MONO)
                    .text_size(px(13.))
                    .child(item.clone())
                    .child(
                        div()
                            .id(("remove", i))
                            .size(px(22.))
                            .rounded(px(4.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .feedback()
                            .fill(t.surface, t.line)
                            .child(
                                svg()
                                    .path("crake/close.svg")
                                    .size(px(16.))
                                    .text_color(t.muted),
                            )
                            .keys()
                            .on_click(cx.listener(move |this, _, _, _| {
                                this.set("never", rest.join("\n"));
                            }))
                            .test_support(),
                    ),
            );
        }
        if self.adding_never {
            chips = chips.child(
                div()
                    .w(px(240.))
                    .h(px(30.))
                    .px(px(8.))
                    .flex()
                    .items_center()
                    .border_1()
                    .border_color(t.accent)
                    .rounded(px(6.))
                    .font_family(fonts::MONO)
                    .text_size(px(13.))
                    .child(Input::new(&self.never_input).appearance(false)),
            );
        } else {
            chips = chips.child(
                small_button("add-never", "Add", t.ink, None, t)
                    .h(px(30.))
                    .keys()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.adding_never = true;
                        this.never_input.update(cx, |f, cx| f.focus(window, cx));
                        cx.notify();
                    }))
                    .test_support(),
            );
        }

        let wait_title = self.title(Titled::DirectWait, t, cx);
        let never_title = self.title(Titled::Never, t, cx);
        group()
            .child(
                div()
                    .py(px(16.))
                    .child(wait_title.line)
                    .child(sub(
                        "Shorter feels faster. Longer avoids routing slow but public servers.",
                        t,
                    ))
                    .children(wait_title.card)
                    .child(div().flex().child(waits)),
            )
            .child(row(
                self.title(Titled::TwoAnswer, t, cx),
                None,
                both,
                true,
                t,
            ))
            .child(row(
                self.title(Titled::ForgetUnused, t, cx),
                Some("Pinned hosts are kept until you forget them."),
                forget,
                true,
                t,
            ))
            .child(
                div()
                    .py(px(16.))
                    .border_t_1()
                    .border_color(t.line)
                    .child(never_title.line)
                    .child(sub(
                        "Personal banking, home devices. Crake leaves these alone even if they don\u{2019}t answer.",
                        t,
                    ))
                    .child(chips),
            )
    }
}
