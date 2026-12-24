//! Freeze the matching entries while the person reviews the copy.
use super::*;

pub(super) struct Preview {
    pub day: Day,
    pub hide: bool,
}

impl Log {
    fn privacy(hide: bool, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let tick = crate::controls::tick_box(
            hide,
            div()
                .size(px(16.))
                .rounded(px(3.))
                .border_1()
                .flex()
                .items_center()
                .justify_center(),
            svg()
                .path("crake/check.svg")
                .size(px(14.))
                .text_color(t.accent_ink),
            t,
        );
        div()
            .id("hide-log-hosts")
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .child(tick)
            .child("Hide host names and addresses")
            .keys()
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(report) = &mut this.report {
                    report.hide = !report.hide;
                }
                this.copied = false;
                cx.notify();
            }))
            .test_support()
    }

    pub(super) fn preview(&self, hide: bool, t: &Theme, cx: &mut Context<Self>) -> Div {
        let actions = div()
            .flex()
            .gap(px(8.))
            .items_center()
            .child(
                outline_button("copy-log", "Copy", px(34.), t)
                    .px(px(12.))
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| this.copy_for_helpdesk(cx)))
                    .test_support(),
            )
            .child(
                outline_button("close-report", "Close", px(34.), t)
                    .px(px(12.))
                    .keys()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.report = None;
                        window.focus(&this.focus, cx);
                        cx.notify();
                    }))
                    .test_support(),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(t.muted)
                    .child(if self.copied { "Copied" } else { "" }),
            );
        let dialog = div().p(px(20.)).w(px(420.)).flex().flex_col().gap(px(12.)).bg(t.panel)
            .rounded(px(12.)).border_1().border_color(t.line)
            .child(div().text_size(px(20.)).line_height(px(26.)).font_weight(FontWeight::BOLD).child("Copy for helpdesk"))
            .child(div().text_color(t.muted).text_size(px(13.)).line_height(px(19.))
                .child("The copy includes every matching entry for this day, including hidden repeats. Review it before copying."))
            .child(Self::privacy(hide,t,cx))
            .child(div().id("log-preview").p(px(12.)).rounded(px(8.)).bg(t.surface)
                .font_family(fonts::MONO).text_size(px(12.)).line_height(px(18.)).max_h(px(320.))
                .overflow_y_scroll().child(self.as_text()))
            .child(actions);
        div()
            .absolute()
            .inset_0()
            .occlude()
            .bg(gpui_kit::rgba(0x12131466))
            .flex()
            .items_center()
            .justify_center()
            .child(dialog)
    }
}
