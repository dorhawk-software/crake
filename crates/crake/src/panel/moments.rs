//! The panel's moments (design/screens/tray-panel.html?moment=…): Crake's
//! first route, said once, and a question that stays under its route.

use super::*;
use crate::model::AlsoAnswered;

/// The first-route notice's key among the notices dismissed.
pub(crate) const FIRST_ROUTE: &str = "first-route";

impl Panel {
    /// Under Crake's first route, once: what just happened, in plain
    /// words, until "Got it".
    pub(super) fn first_route_notice(
        &self,
        d: &Decision,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let first = model.first_route()?;
        let standing = d.action == Some(Action::Undo) && first.ts == d.entry.ts;
        let dismissed = cx
            .global::<crate::prefs::Prefs>()
            .dismissed
            .contains(FIRST_ROUTE);
        if !standing || dismissed {
            return None;
        }
        let host = d
            .entry
            .message
            .strip_prefix("Sent ")
            .and_then(|m| m.split(" through ").next());
        let host = host.or(d.entry.hosts.first().map(String::as_str))?;
        let tunnel = model.display_of(d.entry.tunnel.as_deref());
        let (link, art) = paths::Paths::route(d, model, None).controls(0, t, cx);
        Some(
            div()
                .id("first-route")
                .p(px(12.))
                .rounded(px(8.))
                .bg(t.surface)
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Crake\u{2019}s first route."),
                )
                .child(
                    div()
                        .mt(px(2.))
                        .text_size(px(13.))
                        .text_color(t.muted)
                        .child(crate::said::said(&format!(
                            "Only {host} goes through {tunnel}. Everything else still goes \
                             direct. Moving hosts, Undo and Redo are temporarily unavailable."
                        ))),
                )
                .child(div().flex().mt(px(4.)).child(link))
                .child(art)
                .child(
                    div().flex().mt(px(10.)).child(
                        crate::controls::notice_box("first-route-got-it", "Got it", t.line, t)
                            .keys()
                            .on_click(cx.listener(|this, _, _, _| {
                                this.send(Request::Dismiss(FIRST_ROUTE.into()));
                            }))
                            .test_support(),
                    ),
                ),
        )
    }

    /// Under a route's reason, while another tunnel answered for its host
    /// too, explain why the route stays where it is.
    pub(super) fn also_answered(
        &self,
        i: usize,
        d: &Decision,
        asked: AlsoAnswered,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let names: Vec<&str> = asked
            .others
            .iter()
            .map(|(_, display)| display.as_str())
            .collect();
        let verb = if names.len() == 1 {
            "answers"
        } else {
            "answer"
        };
        let said = format!("{} {verb} for it too.", names.join(" and "));
        let from = d.entry.tunnel.clone().unwrap_or_default();
        let (link, art) = paths::Paths::route(d, self.model.read(cx), Some(names.join(" and ")))
            .controls(i, t, cx);
        let actions = div().flex().items_center().gap(px(16.)).mt(px(4.));
        let keep = asked.keep_key;
        let display = self.model.read(cx).display_of(Some(&from));
        div()
            .child(
                div()
                    .id(("move-paused", i))
                    .text_color(t.ink)
                    .mt(px(6.))
                    .text_size(px(13.))
                    .child(format!("{said} Moving hosts is temporarily unavailable."))
                    .test_support(),
            )
            .child(
                actions
                    .child(
                        div()
                            .id(("keep", i))
                            .text_size(px(13.))
                            .text_color(t.muted)
                            .cursor_pointer()
                            .child(format!("Keep {display}"))
                            .keys()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.send(Request::Dismiss(keep.clone()));
                            }))
                            .test_support(),
                    )
                    .child(div().flex_1())
                    .child(link),
            )
            .child(art)
    }
}
