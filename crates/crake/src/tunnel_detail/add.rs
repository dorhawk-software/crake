//! Tunnel detail's "Add a host": a name, a pattern, an address or a
//! network goes through until it's forgotten.

use super::*;

/// "Add a host", beside its field: the field and the line under it start
/// on one edge.
const ADD_LABEL: f32 = 74.;

impl TunnelDetail {
    /// The field's hint: a name under the tunnel's domain, an address in
    /// its network. Returns the line under it: what `**.` does, or once a
    /// star is typed, what that star does (`stars`).
    pub(super) fn hint(
        &mut self,
        tunnel: &Tunnel,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> String {
        let domain = tunnel
            .dns_domains
            .first()
            .cloned()
            .unwrap_or_else(|| "example.internal".into());
        let net = tunnel
            .learn
            .iter()
            .find(|l| l.contains('/'))
            .or(Some(&tunnel.address))
            .and_then(|a| {
                let mut parts = a.split('.');
                Some(format!("{}.{}", parts.next()?, parts.next()?))
            });
        let hint = format!("name.{domain} or {}.x.x", net.as_deref().unwrap_or("10.x"));
        let typed = self.add.read(cx).value().to_string();
        let takes = super::stars::line(
            super::stars::Typed(&typed),
            super::stars::Domain(&domain),
            super::stars::Net(net.as_deref().unwrap_or("10.40")),
        );
        self.under_text.clone_from(&takes);
        if self.hint != hint {
            self.add
                .update(cx, |f, cx| f.set_placeholder(hint.clone(), window, cx));
            self.hint = hint;
        }
        takes
    }

    pub(super) fn add_form(&self, send_label: String, t: &Theme, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_wrap()
            .gap(px(12.))
            .items_center()
            .pt(px(14.))
            .border_t_1()
            .border_color(t.line)
            .child(
                div()
                    .id("add-label")
                    .w(px(ADD_LABEL))
                    .flex_none()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Add a host"),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(240.))
                    .h(px(36.))
                    .px(px(1.))
                    .flex()
                    .items_center()
                    .border_1()
                    .border_color(t.line_strong)
                    .rounded(px(6.))
                    .bg(t.panel)
                    .font_family(fonts::MONO)
                    .text_size(px(13.))
                    .child(Input::new(&self.add).appearance(false)),
            )
            .child(
                div()
                    .id("send")
                    .h(px(36.))
                    .px(px(14.))
                    .flex()
                    .items_center()
                    .rounded(px(6.))
                    .bg(t.accent)
                    .text_color(t.accent_ink)
                    .font_weight(FontWeight::BOLD)
                    .cursor_pointer()
                    .child(send_label)
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| this.send_added(cx)))
                    .test_support(),
            )
    }

    /// Under "Add a host": what else the field takes, or why craked didn't
    /// take what's in it.
    pub(super) fn under_the_field(&self, message: String, t: &Theme) -> Div {
        let (text, color) = match &self.refused_message {
            Some(why) => (why.clone(), t.danger),
            None => (message, t.muted),
        };
        div()
            .pt(px(8.))
            .pl(px(ADD_LABEL + 12. + 1.))
            .text_size(px(13.))
            .line_height(px(19.))
            .text_color(color)
            .child(crate::said::said(&text))
    }

    /// "Send through X": a name, a pattern, an address or a network goes
    /// through until it's forgotten.
    pub(super) fn send_added(&mut self, cx: &mut Context<Self>) {
        let text = self.add.read(cx).value().trim().to_owned();
        if text.is_empty() {
            return;
        }
        self.model.update(cx, |m, _| m.added = None);
        self.sent_text = Some(text.clone());
        self.send(Request::Add(self.tunnel.clone(), text));
    }

    /// craked answered: the row it's in, shown, or why not under the field,
    /// with what was typed left in it.
    pub(super) fn add_answered(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(added) = self.model.read(cx).added.clone() else {
            return;
        };
        let mine = added.tunnel == self.tunnel && self.sent_text.as_ref() == Some(&added.text);
        if !mine {
            return;
        }
        self.sent_text = None;
        match added.answer {
            Err(why) => self.refused_message = Some(why),
            Ok(target) => {
                self.refused_message = None;
                self.add.update(cx, |f, cx| f.set_value("", window, cx));
                self.tab = Tab::Pinned;
                self.shown_host = Some(target);
                self.scroll_to_host.set(true);
            }
        }
    }
}
