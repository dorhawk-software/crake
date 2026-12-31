//! A short name's question while it waits for you
//! (design/proposals/waiting-for-you.html; `model::waiting`): the notice
//! that needs you, first under the header, in leftover-warning.html's
//! amber (3). "Use ACME's" for each tunnel still up that knows the name,
//! in try order, none recommended; "Not now" puts it off (the log's row
//! can still answer it that day).

use super::*;

/// Room for this many tunnels' "Use …" per question in their ids.
pub(crate) const CHOICES: usize = 8;

impl Panel {
    pub(super) fn question_notices(
        &self,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        model
            .waiting()
            .into_iter()
            .enumerate()
            .map(|(i, w)| question_notice(i, &w, model, t, cx).into_any_element())
            .collect()
    }
}

fn question_notice(
    i: usize,
    w: &crate::model::Waiting,
    model: &Model,
    t: &Theme,
    cx: &mut Context<Panel>,
) -> impl IntoElement + use<> {
    let mut actions = div();
    for (j, (tunnel, full)) in w.choices.iter().enumerate() {
        let display = model.display_of(Some(tunnel));
        let request = Request::UseShortName(tunnel.clone(), w.name.clone(), full.clone());
        actions = actions.child(
            choice(j, full, t).child(
                answer(
                    ("question-use", i * CHOICES + j),
                    format!("Use {}", crate::model::waiting::possessive(&display)),
                    t,
                )
                .keys()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.send(request.clone());
                    cx.notify();
                }))
                .test_support(),
            ),
        );
    }
    let key = w.key.clone();
    let later = crate::controls::not_now(("question-not-now", i), t)
        .h(px(28.))
        .px(px(5.))
        .keys()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.send(Request::Dismiss(key.clone()));
            cx.notify();
        }))
        .test_support();
    let title = crate::notify::short_title(&w.name, w.choices.len());
    div()
        .id(("question", i))
        .mx(px(16.))
        .mb(px(10.))
        .px(px(12.))
        .py(px(12.))
        .rounded(px(8.))
        .bg(t.warning_soft)
        .border_1()
        .border_color(t.warning_line)
        .text_size(px(13.))
        .line_height(px(20.))
        .child(
            div()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(crate::said::said(&title).about(&w.name)),
                        )
                        .child(later),
                )
                .child(
                    div()
                        .mt(px(4.))
                        .line_height(px(18.))
                        .child("The site won’t open until you choose."),
                )
                .child(actions),
        )
        .test_support()
}

pub(super) fn choice(index: usize, full_name: &str, t: &Theme) -> Div {
    div()
        .mt(px(8.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(paths::building(index, t))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .font_family(fonts::MONO)
                .text_size(px(12.))
                .child(full_name.to_owned()),
        )
}

pub(super) fn answer(
    id: impl Into<gpui_kit::ElementId>,
    label: String,
    t: &Theme,
) -> crate::motion::Hover {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(30.))
        .min_w(px(118.))
        .px(px(10.))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .border_1()
        .border_color(t.muted)
        .rounded(px(6.))
        .cursor_pointer()
        .active(|s| s.border_color(t.accent).text_color(t.accent))
        .feedback()
        .fill(t.panel, t.accent_soft)
        .child(label)
}

impl Panel {
    pub(super) fn route_questions(
        &self,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        model
            .decisions(DECISIONS)
            .iter()
            .enumerate()
            .filter(|(_, d)| d.action == Some(Action::Send))
            .filter_map(|(i, d)| {
                let key = format!("leave:{}", d.entry.ts);
                if cx.global::<crate::prefs::Prefs>().dismissed.contains(&key) {
                    return None;
                }
                let (link, art) = paths::Paths::route(d, model, None).controls(i, t, cx);

                let actions = self.approval(i, &d.entry, t, cx).child(link);
                Some(
                    div()
                        .mx(px(16.))
                        .mb(px(10.))
                        .p(px(12.))
                        .rounded(px(8.))
                        .bg(t.warning_soft)
                        .border_1()
                        .border_color(t.warning_line)
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(crate::said::said(&d.entry.message)),
                        )
                        .child(
                            div()
                                .mt(px(4.))
                                .text_size(px(13.))
                                .line_height(px(18.))
                                .children(d.entry.reason.as_deref().map(crate::said::said)),
                        )
                        .child(actions)
                        .child(art)
                        .into_any_element(),
                )
            })
            .collect()
    }
}

impl Panel {
    fn approval(
        &self,
        i: usize,
        entry: &crake_proto::LogEntry,
        t: &Theme,
        cx: &mut Context<Panel>,
    ) -> Div {
        let tunnel_label = self.model.read(cx).display_of(entry.tunnel.as_deref());
        let leave_key = format!("leave:{}", entry.ts);
        let send = decisions::request(&Action::Send, entry, 0)
            .expect("a question about a host names its tunnel");
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .items_center()
            .mt(px(8.))
            .child(
                button(("act", i), format!("Send through {tunnel_label}"), t)
                    .border_color(t.muted)
                    .px(px(10.))
                    .h(px(30.))
                    .text_color(t.ink)
                    .keys()
                    .on_click(cx.listener(move |this, _, _, _| this.send(send.clone())))
                    .test_support(),
            )
            .child(
                button(("leave", i), "Leave it", t)
                    .border_color(t.muted)
                    .px(px(10.))
                    .h(px(30.))
                    .text_color(t.ink)
                    .keys()
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.send(Request::Dismiss(leave_key.clone()))
                    }))
                    .test_support(),
            )
            .child(div().flex_1())
    }
}
