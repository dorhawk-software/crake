//! OpenVPN 3 left a connection running (design/proposals/leftover-openvpn3.html,
//! A2, in leftover-warning.html's amber, 3): the session ended, its process
//! didn't. Crake doesn't end another program's process: it says how, with
//! the command to copy, and "Got it" beside it. Gone by itself once the
//! process has ended.

use super::*;

/// How long "Copied" stays after Copy.
const COPIED_FOR: Duration = Duration::from_secs(3);

impl Panel {
    pub(super) fn leftover_notices(
        &self,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let dismissed = &cx.global::<crate::prefs::Prefs>().dismissed;
        let shown: Vec<_> = model
            .leftovers
            .iter()
            .filter(|l| !dismissed.contains(&l.dismiss_key()))
            .cloned()
            .collect();
        shown
            .into_iter()
            .enumerate()
            .map(|(i, l)| self.leftover_notice(i, &l, t, cx).into_any_element())
            .collect()
    }

    fn leftover_notice(
        &self,
        i: usize,
        l: &crate::model::Leftover,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let command = format!("sudo kill -9 {}", l.pid);
        let copied = self
            .leftover_copied
            .is_some_and(|(pid, at)| pid == l.pid && at.elapsed() < COPIED_FOR);
        let key = l.dismiss_key();
        let pid = l.pid;
        div()
            .id(("leftover", i))
            .mx(px(18.))
            .mb(px(10.))
            .px(px(12.))
            .py(px(10.))
            .rounded(px(8.))
            .bg(t.warning_soft)
            .border_1()
            .border_color(t.warning_line)
            .flex()
            .gap(px(10.))
            .text_size(px(13.))
            .line_height(px(20.))
            .child(warning_icon(t))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(crake_proto::LEFT_RUNNING),
                    )
                    .child(div().mt(px(1.)).text_color(t.muted).child(format!(
                        "Its {} session ended, but the process kept going: it reconnects on its \
                         own and changes your other tunnels\u{2019} DNS. Stop it in a terminal:",
                        l.session
                    )))
                    .child(
                        div()
                            .mt(px(8.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(crate::controls::command_box(
                                ("leftover-command", i),
                                command.clone(),
                                t.warning_line,
                                t.panel,
                            ))
                            .child(self.copy_button(i, &command, pid, copied, t, cx))
                            .child(
                                crate::controls::notice_box(
                                    ("leftover-got-it", i),
                                    "Got it",
                                    t.warning_line,
                                    t,
                                )
                                .keys()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.send(Request::Dismiss(key.clone()));
                                    cx.notify();
                                }))
                                .test_support(),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(8.))
                            .text_color(t.muted)
                            .child("This note goes away by itself once the process ends."),
                    ),
            )
            .test_support()
    }
}

impl Panel {
    /// Copy, a word; "Copied" for a moment after.
    fn copy_button(
        &self,
        i: usize,
        command: &str,
        pid: u32,
        copied: bool,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let text = command.to_owned();
        crate::controls::notice_box(
            ("leftover-copy", i),
            if copied { "Copied" } else { "Copy" },
            t.warning_line,
            t,
        )
        .when(copied, |b| b.text_color(t.muted))
        .keys()
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            this.leftover_copied = Some((pid, Instant::now()));
            cx.notify();
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(COPIED_FOR).await;
                this.update(cx, |_, cx| cx.notify()).ok();
            })
            .detach();
        }))
        .test_support()
    }
}

/// The bird's head with an amber triangle: three layers, each one colour.
pub(super) fn warning_icon(t: &Theme) -> impl IntoElement + use<> {
    sized_warning_icon(t, px(24.))
}

/// The head with the amber triangle at `size`: a notice that needs the
/// person (New tunnel's draws it at 22 px, as another-machine.html).
pub(crate) fn sized_warning_icon(t: &Theme, size: gpui_kit::Pixels) -> impl IntoElement + use<> {
    let layer = |path: &'static str, color| {
        svg()
            .absolute()
            .top_0()
            .left_0()
            .size(size)
            .path(path)
            .text_color(color)
    };
    div()
        .relative()
        .flex_none()
        .size(size)
        .child(layer("crake/head-warning.svg", t.ink))
        .child(layer("crake/warning-triangle.svg", t.warning))
        .child(layer("crake/warning-mark.svg", t.on_warning))
}
