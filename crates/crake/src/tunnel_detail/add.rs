//! Tunnel detail's "Add a host": a name, a pattern, an address or a
//! network goes through until it's forgotten.

use super::*;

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

    pub(super) fn rules(
        &self,
        tunnel: &Tunnel,
        hint_text: String,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let send = if tunnel.is() == crake_proto::TunnelState::Connected {
            format!("Send through {}", tunnel.display)
        } else {
            "Pin for next connection".into()
        };
        div()
            .mt(px(16.))
            .border_t_1()
            .border_color(t.line)
            .pt(px(12.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .min_h(px(28.))
                    .child(what_adding_does(tunnel, t.muted))
                    .when(!tunnel.full_tunnel, |d| {
                        d.child(
                            crate::controls::action(
                                "add-host",
                                if self.adding {
                                    "Close"
                                } else {
                                    "Add a host…"
                                },
                                t,
                            )
                            .keys()
                            .on_click(
                                cx.listener(|this, _, window, cx| this.toggle_add(window, cx)),
                            )
                            .test_support(),
                        )
                    }),
            )
            .children(policy(tunnel, t))
            .child(crate::motion::Disclosure {
                id: "add-form".into(),
                open: self.adding && !tunnel.full_tunnel,
                body: div()
                    .child(self.add_form(send, t, cx))
                    .child(self.under_the_field(hint_text, t)),
                opening: Some(self.reveal_add.clone()),
            })
    }

    fn toggle_add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.adding = !self.adding;
        if self.adding {
            self.reveal_add.set(true);
            self.add.update(cx, |field, cx| field.focus(window, cx));
        } else {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }

    fn add_form(&self, send_label: String, t: &Theme, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .items_center()
            .pt(px(8.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(240.))
                    .h(px(34.))
                    .px(px(1.))
                    .flex()
                    .items_center()
                    .border_1()
                    .border_color(t.line_strong)
                    .rounded(px(6.))
                    .bg(t.panel)
                    .font_family(fonts::MONO)
                    .text_size(px(13.))
                    .child(Input::new(&self.add).appearance(false).text_size(px(13.))),
            )
            .child(
                div()
                    .id("send")
                    .h(px(34.))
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
                self.adding = false;
                self.selected = None;
                self.refused_message = None;
                self.add.update(cx, |f, cx| f.set_value("", window, cx));
                self.tab = Tab::Pinned;
                self.shown_host = Some(target);
                self.scroll_to_host.set(true);
            }
        }
    }
}

/// Beside "Add a host…": who manages the tunnel, or that adding goes past
/// its list (`limit`).
fn what_adding_does(tunnel: &Tunnel, muted: gpui_kit::Rgba) -> Div {
    let title = div().font_weight(FontWeight::BOLD);
    if tunnel.managed {
        return title.child(format!("Managed by {}", facts::organisation(tunnel)));
    }
    if !super::limit::limited(tunnel) {
        return title.child("Routing");
    }
    div().text_size(px(13.)).text_color(muted).child(format!(
        "A host you add goes through {} too, even if it isn\u{2019}t on the list.",
        tunnel.display
    ))
}
