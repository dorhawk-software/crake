//! New tunnel, step 3: what goes through it, how long hosts are kept, and
//! the sentence that sums the tunnel up.

use super::*;

impl NewTunnel {
    pub(super) fn routing(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let mut modes = block().mt(px(16.));
        // Another machine can't take everything (another-machine.html, 3).
        let offered = if self.is_link() {
            &MODES[..MODES.len() - 1]
        } else {
            &MODES[..]
        };
        for (i, &(id, name, sub, tag)) in offered.iter().enumerate() {
            modes = modes.child(
                choice(
                    ("mode", i),
                    self.mode == id,
                    Place::of(i, offered.len()),
                    name,
                    sub,
                    Some(tag).filter(|t| !t.is_empty()),
                    t,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.mode = id;
                    cx.notify();
                }))
                .test_support(),
            );
        }
        // "Only what I list": what goes through.
        let list_box = (self.mode == "list").then(|| {
            let mut chips = div().flex().flex_wrap().gap(px(8.));
            for (i, item) in self.list.iter().enumerate() {
                chips = chips.child(
                    div()
                        .h(px(30.))
                        .pl(px(10.))
                        .pr(px(6.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .rounded(px(6.))
                        .bg(t.surface)
                        .font_family(fonts::MONO)
                        .text_size(px(13.))
                        .child(item.clone())
                        .child(
                            div()
                                .id(("unlist", i))
                                .size(px(20.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .child(svg().path("crake/close.svg").size(px(16.)).text_color(t.muted))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.list.remove(i);
                                    cx.notify();
                                })),
                        ),
                );
            }
            chips = chips.child(if self.adding_list {
                div()
                    .w(px(260.))
                    .h(px(30.))
                    .px(px(8.))
                    .flex()
                    .items_center()
                    .border_1()
                    .border_color(t.accent)
                    .rounded(px(6.))
                    .bg(t.panel)
                    .font_family(fonts::MONO)
                    .text_size(px(13.))
                    .child(Input::new(&self.list_input).appearance(false))
                    .into_any_element()
            } else {
                quiet("add-listed", "Add", px(30.), t)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.adding_list = true;
                        this.list_input.update(cx, |f, cx| f.focus(window, cx));
                        cx.notify();
                    }))
                    .test_support()
                    .into_any_element()
            });
            div()
                .mt(px(16.))
                .child(label("Send these through"))
                .child(chips)
                .child(
                    div()
                        .mt(px(6.))
                        .text_size(px(13.))
                        .line_height(px(19.))
                        .text_color(t.muted)
                        .child("Names (**.example.internal) and networks (10.40.0.0/16). Nothing else goes through it."),
                )
        });
        // What the gateway pushed when it last connected.
        let suggests = (!self.suggested.is_empty()).then(|| {
            let mut chips = div().flex().flex_wrap().gap(px(6.)).mt(px(8.));
            for s in &self.suggested {
                chips = chips.child(
                    div()
                        .py(px(3.))
                        .px(px(8.))
                        .rounded(px(6.))
                        .bg(t.panel)
                        .font_family(fonts::MONO)
                        .text_size(px(13.))
                        .child(s.clone()),
                );
            }
            div()
                .mt(px(16.))
                .py(px(12.))
                .px(px(14.))
                .rounded(px(8.))
                .bg(t.surface)
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("The gateway suggests"),
                )
                .child(chips)
                .child(
                    checkbox(
                        "send-suggested",
                        self.send_suggested,
                        "Send these through from the start, without waiting",
                        t,
                        cx.listener(|this, _, _, cx| {
                            this.send_suggested = !this.send_suggested;
                            cx.notify();
                        }),
                    )
                    .mt(px(12.)),
                )
        });
        let summary = if self.is_link() {
            self.machine_summary(cx).into_any_element()
        } else {
            self.summary(cx).into_any_element()
        };
        div()
            .child(heading("What should go through it?"))
            .child(modes)
            .when(self.is_link(), |d| {
                d.child(self.machine_cant_take_all(t.muted))
            })
            .children(list_box)
            .children(suggests)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .mt(px(16.))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Forget hosts unused for"),
                    )
                    .child(self.dropdown(
                        "forget",
                        vec![
                            ("1".into(), "1 day".into()),
                            ("7".into(), "7 days".into()),
                            ("30".into(), "30 days".into()),
                            ("never".into(), "Never".into()),
                        ],
                        self.forget.clone(),
                        Some(px(140.)),
                        t,
                        cx,
                        |this, v, _| this.forget = v,
                    )),
            )
            .child(
                div()
                    .mt(px(16.))
                    .pt(px(14.))
                    .border_t_1()
                    .border_color(t.line)
                    .text_size(px(14.))
                    .line_height(px(21.))
                    .child(summary),
            )
    }

    /// "Nordbank will connect with AnyConnect, sign you in through your
    /// browser, and learn which hosts need it as it goes."
    pub(super) fn summary(&self, cx: &Context<Self>) -> String {
        // Step 1 isn't left without a name or a protocol.
        let name = self.display_name(cx);
        let protocol = match self
            .protocol()
            .expect("step 1 isn\u{2019}t left without a protocol")
        {
            "anyconnect" => "AnyConnect",
            "gp" => "GlobalProtect",
            "pulse" => "Ivanti Connect Secure",
            "nc" => "Network Connect",
            "fortinet" => "Fortinet SSL VPN",
            "f5" => "F5 BIG-IP",
            "openvpn3" => "OpenVPN 3",
            "openvpn" => "OpenVPN",
            "ipsec" => "IPsec",
            _ => "Array Networks",
        };
        let sign_in = match self.method {
            _ if self.protocol.starts_with("openvpn") => "ask what the profile needs",
            _ if self.protocol == "ipsec" => "ask for your password",
            "password" => "ask for your password",
            "certificate" => "use your certificate",
            _ => "sign you in through your browser",
        };
        let route = self.route();
        format!("{name} will connect with {protocol}, {sign_in}, and {route}.")
    }

    /// What the mode does, as the summing up says it.
    pub(super) fn route(&self) -> &'static str {
        match self.mode {
            "ask" => "ask you before sending any host through",
            "list" => "send only what you list",
            "full" => "send everything through it",
            _ => "learn which hosts need it as it goes",
        }
    }
}
