//! Settings, Names: asking the tunnels about unknown names, keeping internal
//! names private.

use super::*;

impl Settings {
    pub(super) fn names(
        &self,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut chips = div().flex().flex_col().gap(px(12.)).mt(px(16.));
        let mut any = false;
        for tunnel in model
            .try_order()
            .into_iter()
            .chain(model.tunnels.iter().filter(|t| t.full_tunnel))
        {
            for d in &tunnel.dns_domains {
                any = true;
                chips = chips.child(
                    div()
                        .min_h(px(20.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .justify_between()
                        .text_size(px(13.))
                        .child(div().font_family(fonts::MONO).child(format!("**.{d}")))
                        // Whose DNS answers for it.
                        .child(div().text_size(px(14.)).child(format!(
                            "{} DNS",
                            crate::model::waiting::possessive(&tunnel.display)
                        ))),
                );
            }
        }
        if !any {
            chips = chips.child(
                div()
                    .text_size(px(13.))
                    .text_color(t.muted)
                    .child("None yet."),
            );
        }
        let private = model.setting("keep_private") == "true";
        let ask = model.setting("ask_unknown") == "true";
        let pushed = self.title(Titled::TunnelNames, t, cx);
        group()
            .child(row_below(
                self.title(Titled::KeepPrivate, t, cx),
                "On, a name such as wiki.acme.internal never goes to your provider’s DNS, even when ACME is off. Off, your provider might see it.",
                toggle("private", private, t)
                    .map(|b| self.focus_match(Titled::KeepPrivate, b))
                    .keys()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.follow(Titled::KeepPrivate);
                        cx.notify();
                        this.set("keep_private", (!private).to_string());
                    }))
                    .test_support(),
                not_kept(model, t),
                t,
            ))
            .child(row(
                self.title(Titled::FindUnknown, t, cx),
                Some("If your usual DNS doesn’t know a name, Crake asks your tunnels in order. Each one asked sees the name, even a typo."),
                toggle("ask-unknown", ask, t)
                    .map(|b| self.focus_match(Titled::FindUnknown, b))
                    .keys()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.follow(Titled::FindUnknown);
                        cx.notify();
                        this.set("ask_unknown", (!ask).to_string());
                    }))
                    .test_support(),
                true,
                t,
            ))
            .child(
                div()
                    .py(px(16.))
                    .border_t_1()
                    .border_color(t.line)
                    .child(pushed.line)
                    .child(sub(
                        "Your gateways supply these names when they connect.",
                        t,
                    ))
                    .children(pushed.card)
                    .child(chips),
            )
    }
}

/// Why the names aren't kept private although the setting is on (craked
/// can't answer for them now: `hush::why_not`), under the setting.
fn not_kept(model: &Model, t: &Theme) -> Option<AnyElement> {
    let why = model.setting("keep_private_trouble");
    (model.setting("keep_private") == "true" && !why.is_empty()).then(|| {
        div()
            .id("private-trouble")
            .text_size(px(13.))
            .line_height(px(19.))
            .text_color(t.danger)
            .child(format!("Not kept private right now. {why}"))
            .test_support()
            .into_any_element()
    })
}
