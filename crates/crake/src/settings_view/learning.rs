//! Settings, Learning: how long to wait, when two tunnels answer, forget
//! after, the never list.

use super::*;
pub(super) const HOVER: std::time::Duration = std::time::Duration::from_millis(160);

impl Settings {
    pub(super) fn learning(
        &self,
        model: &Model,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        // Wait for a direct answer: 1, 2, 3 or 5 s.
        let wait = model.setting("probe_wait_secs").to_owned();
        let values = ["1", "2", "3", "5"];
        let chosen = values.iter().position(|v| *v == wait);
        let mut waits = div()
            .relative()
            .flex()
            .gap(px(4.))
            .p(px(4.))
            .rounded(px(10.))
            .bg(t.surface);
        if let Some(i) = chosen {
            waits = waits.child(sheet(i, t.accent, window, cx));
        }
        for (i, n) in values.into_iter().enumerate() {
            let selected = chosen == Some(i);
            waits = waits.child(
                div()
                    .id(("wait", i))
                    .when(selected, |b| self.focus_match(Titled::DirectWait, b))
                    .w(wait_width(i))
                    .h(px(32.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .font_weight(FontWeight::SEMIBOLD)
                    .when(!selected, |b| {
                        b.active(|s| s.bg(t.accent_soft).text_color(t.accent))
                    })
                    .feedback()
                    .timed(HOVER)
                    .map(|b| {
                        if selected {
                            b.text_color(t.panel)
                        } else {
                            b.fill(t.surface, t.nav_hover).text_color(t.ink)
                        }
                    })
                    .child(format!("{n} s"))
                    .keys()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.follow(Titled::DirectWait);
                        if this.model.read(cx).setting("probe_wait_secs") == n {
                            this.transitions.replay(Titled::DirectWait);
                        }
                        cx.notify();
                        this.set("probe_wait_secs", n.to_owned());
                    }))
                    .test_support(),
            );
        }

        let both = self.both_picker(model, t, cx);
        let forget = select(
            self,
            "forget",
            px(98.),
            &[
                ("1", "1 day"),
                ("7", "7 days"),
                ("30", "30 days"),
                ("never", "Never"),
            ],
            model.setting("forget_after_days"),
            t,
            cx,
            |this, value, _| {
                this.follow(Titled::ForgetUnused);
                this.set("forget_after_days", value)
            },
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
                                    .size(px(18.))
                                    .text_color(t.ink),
                            )
                            .keys()
                            .on_click(cx.listener(move |this, _, _, _| {
                                this.set("never", rest.join("\n"));
                            }))
                            .test_support(),
                    ),
            );
        }
        let form = div().flex().gap(px(8.)).mt(px(12.)).child(
            div()
                .w(px(340.))
                .h(px(34.))
                .px(px(12.))
                .flex()
                .items_center()
                .border_1()
                .border_color(t.line_strong)
                .rounded(px(6.))
                .bg(t.panel)
                .child(Input::new(&self.never_input).appearance(false).px(px(0.))),
        );
        let form = form.child(
            small_button("add-never", "Add", t.ink, None, t)
                .h(px(34.))
                .keys()
                .on_click(cx.listener(|this, _, window, cx| {
                    this.add_rule(window, cx);
                    cx.notify();
                }))
                .test_support(),
        );

        let wait_title = self.title(Titled::DirectWait, t, cx);
        let never_title = self.title(Titled::Never, t, cx);
        group().mt(px(8.))
            .child(row(wait_title,Some("A shorter wait tries your tunnels sooner. A longer wait gives slow public sites more time. Each tunnel tried sees the site’s address."),waits,false,t))
            .child(row(
                self.title(Titled::TwoAnswer, t, cx),
                Some("Crake tries your tunnels when a site doesn’t answer directly."),
                both,
                true,
                t,
            ))
            .child(row(
                self.title(Titled::ForgetUnused, t, cx),
                Some("After that, Crake tries the host directly first again. Pinned hosts stay."),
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
                        "Crake leaves these alone even if they don’t answer.",
                        t,
                    ))
                    .child(chips).child(form).children(self.rule_error.map(|error|div().mt(px(6.)).text_color(t.danger).child(error))).children(never_title.card),
            )
    }

    pub(super) fn both_picker(
        &self,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        select(
            self,
            "both",
            px(175.),
            &[
                ("ask", "Ask me"),
                ("faster", "Use the faster one"),
                ("first", "Use the first in order"),
            ],
            model.setting("both"),
            t,
            cx,
            |this, value, _| {
                this.follow(Titled::TwoAnswer);
                this.set("both", value)
            },
        )
        .into_any_element()
    }

    pub(super) fn edit_rule(
        &mut self,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let InputEvent::PressEnter { .. } = event {
            self.add_rule(window, cx);
        } else if matches!(event, InputEvent::Change) && self.rule_error.take().is_some() {
            cx.notify();
        }
    }

    pub(super) fn add_rule(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let item = self
            .never_input
            .read(cx)
            .value()
            .trim()
            .to_ascii_lowercase();
        let mut list = self.model.read(cx).setting_list("never");
        self.rule_error = if item.is_empty() {
            None
        } else if !valid(&item) {
            Some("Try a host name such as home.example.")
        } else if list.contains(&item) {
            Some("Already on the list.")
        } else {
            list.push(item);
            self.set("never", list.join("\n"));
            self.never_input
                .update(cx, |field, cx| field.set_value("", window, cx));
            None
        };
        self.never_input
            .update(cx, |field, cx| field.focus(window, cx));
        cx.notify();
    }
}

fn valid(text: &str) -> bool {
    const MAX_NAME: usize = 253;
    let (host, bits) = text
        .split_once('/')
        .map_or((text, None), |(host, bits)| (host, Some(bits)));
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return bits.is_none_or(|b| prefix(b, ip));
    }
    bits.is_none()
        && host.len() <= MAX_NAME
        && !host.chars().all(|c| c.is_ascii_digit() || c == '.')
        && host.split('.').all(valid_part)
}
fn prefix(text: &str, ip: std::net::IpAddr) -> bool {
    let limit = if ip.is_ipv4() { u32::BITS } else { u128::BITS };
    text.len() <= limit.to_string().len()
        && text.bytes().all(|c| c.is_ascii_digit())
        && text.parse::<u32>().is_ok_and(|n| n <= limit)
}
fn valid_part(text: &str) -> bool {
    const MAX_PART: usize = 63;
    let part = text;
    matches!(part, "**")
        || (!part.is_empty()
            && part.len() <= MAX_PART
            && !part.starts_with('-')
            && !part.ends_with('-')
            && !part.contains("**")
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '*')))
}

fn wait_width(i: usize) -> Pixels {
    if i == 0 { px(48.) } else { px(50.) }
}

fn sheet(
    index: usize,
    fill: gpui_kit::Rgba,
    window: &mut Window,
    cx: &mut Context<Settings>,
) -> Div {
    let left = (0..index).fold(px(4.), |x, i| x + wait_width(i) + px(4.));
    let state = window.use_keyed_state("wait-sheet", cx, |_, _| None);
    let x = state.update(cx, |state, cx| {
        crate::log_view::slide(state, left, window, crate::motion::enabled(cx))
    });
    div()
        .absolute()
        .left(x)
        .top(px(4.))
        .w(wait_width(index))
        .h(px(32.))
        .rounded(px(6.))
        .bg(fill)
}
