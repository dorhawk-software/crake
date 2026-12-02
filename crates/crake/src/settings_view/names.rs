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
        let mut chips = div().flex().flex_wrap().gap(px(8.)).mt(px(10.));
        let mut any = false;
        for tunnel in &model.tunnels {
            for d in &tunnel.dns_domains {
                any = true;
                chips = chips.child(
                    div()
                        .h(px(30.))
                        .px(px(10.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .rounded(px(6.))
                        .bg(t.surface)
                        .text_size(px(13.))
                        .child(div().font_family(fonts::MONO).child(format!("**.{d}")))
                        // Whose DNS answers for it.
                        .child(div().text_color(t.muted).child(format!(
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
            .child(
                div()
                    .py(px(16.))
                    .child(pushed.line)
                    .child(sub("Pushed by your gateways when they connect.", t))
                    .children(pushed.card)
                    .child(chips),
            )
            .child(row_below(
                self.title(Titled::KeepPrivate, t, cx),
                "Names like wiki.acme.internal never go to your internet provider\u{2019}s DNS.",
                toggle("private", private, t)
                    .keys()
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.set("keep_private", (!private).to_string());
                    }))
                    .test_support(),
                not_kept(model, t),
                t,
            ))
            .child(row(
                self.title(Titled::FindUnknown, t, cx),
                Some(
                    "Crake asks one tunnel after another until one knows the name. Off, an internal name outside the list above may not be found.",
                ),
                toggle("ask-unknown", ask, t)
                    .keys()
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.set("ask_unknown", (!ask).to_string());
                    }))
                    .test_support(),
                true,
                t,
            ))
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
