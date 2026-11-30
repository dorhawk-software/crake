//! New tunnel, step 2: how it signs in (browser, password, certificate).

use super::*;

impl NewTunnel {
    pub(super) fn sign_in(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        if self.protocol == "ipsec" {
            return self.ipsec_sign_in(t, cx);
        }
        if self.protocol == "openvpn" {
            return div()
                .child(heading("How do you sign in?"))
                .child(
                    div()
                        .mt(px(18.))
                        .py(px(14.))
                        .px(px(16.))
                        .rounded(px(8.))
                        .bg(t.surface)
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("As the profile says"),
                        )
                        .child(div().text_color(t.muted).child(
                            "Crake asks what the profile needs, a password, a code or a sign-in in your browser, when you switch the tunnel on.",
                        )),
                )
                .into_any_element();
        }
        let no_browser = self.no_browser();
        let mut methods = block().mt(px(16.));
        for (i, (id, name, sub)) in METHODS.into_iter().enumerate() {
            let on = self.method == id;
            let unavailable = id == "browser" && no_browser.is_some();
            methods = methods.child(
                choice(
                    ("method", i),
                    on,
                    Place::of(i, METHODS.len()),
                    name,
                    sub,
                    None,
                    t,
                )
                .when(unavailable, |c| {
                    c.child(
                        div()
                            .flex_none()
                            .text_size(px(12.))
                            .text_color(t.muted)
                            .child("Not available"),
                    )
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.method = id;
                    this.problem = None;
                    cx.notify();
                }))
                .test_support(),
            );
        }
        let detail = self.method_detail(t, cx);
        let why = no_browser.filter(|_| self.method == "browser");
        div()
            .child(heading("How do you sign in?"))
            .child(methods)
            .when_some(why, |d, why| {
                d.child(
                    div()
                        .mt(px(10.))
                        .text_size(px(13.))
                        .line_height(px(19.))
                        .text_color(t.ink)
                        .child(why),
                )
            })
            .children(detail)
            // Kept for every way of signing in (craked keeps the session).
            .child(
                checkbox(
                    "keep-signed-in",
                    self.keep_signed_in,
                    "Stay signed in for 12 hours, if the gateway allows it",
                    t,
                    cx.listener(|this, _, _, cx| {
                        this.keep_signed_in = !this.keep_signed_in;
                        cx.notify();
                    }),
                )
                .mt(px(16.))
                .test_support(),
            )
            .child(
                div()
                    .mt(px(16.))
                    .child(
                        fold(
                            "advanced",
                            self.advanced,
                            "Advanced",
                            "2 settings".into(),
                            t,
                        )
                        .rounded(px(8.))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.advanced = !this.advanced;
                            cx.notify();
                        }))
                        .test_support(),
                    )
                    .when(self.advanced, |d| {
                        d.child(
                            checkbox(
                                "client-version",
                                self.client_version,
                                "Report a different client version",
                                t,
                                cx.listener(|this, _, _, cx| {
                                    this.client_version = !this.client_version;
                                    cx.notify();
                                }),
                            )
                            .mt(px(12.)),
                        )
                        .child(
                            checkbox(
                                "weak-ciphers",
                                self.weak_ciphers,
                                "Allow weak ciphers",
                                t,
                                cx.listener(|this, _, _, cx| {
                                    this.weak_ciphers = !this.weak_ciphers;
                                    cx.notify();
                                }),
                            )
                            .mt(px(10.))
                            .child(
                                div()
                                    .text_color(t.muted)
                                    .child("(only if your gateway is very old)"),
                            ),
                        )
                    }),
            )
            .into_any_element()
    }

    /// What the chosen method needs: a username, where the certificate comes
    /// from, or how the browser sign-in goes.
    fn method_detail(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        match self.method {
            "password" => Some(div()
                .mt(px(16.))
                .child(label("Username"))
                .child(div().max_w(px(320.)).child(field(&self.user, false, t)))
                .child(
                    div()
                        .mt(px(8.))
                        .text_size(px(13.))
                        .text_color(t.muted)
                        .child("Your password goes to the system keyring, never into Crake\u{2019}s files."),
                )),
            "certificate" => {
                let chosen = self.cert_file.as_ref().map(|(n, _)| n.clone());
                let mut from = div().flex();
                let at = CERT_FROM
                    .iter()
                    .position(|(id, _)| *id == self.cert_source);
                for (i, (id, name)) in CERT_FROM.into_iter().enumerate() {
                    from = from.child(
                        crate::controls::segment(("cert", i), i, CERT_FROM.len(), at, px(36.), t)
                            .px(px(14.))
                            .text_size(px(13.))
                            .child(name)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.cert_source = id;
                                this.problem = None;
                                cx.notify();
                            }))
                            .test_support(),
                    );
                }
                Some(div()
                    .mt(px(16.))
                    .child(label("Certificate from"))
                    .child(from)
                    .when(self.cert_source == "file", |d| {
                        d.child(
                            div()
                                .mt(px(10.))
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .child(
                                    quiet(
                                        "choose-cert",
                                        if chosen.is_some() { "Choose another\u{2026}" } else { "Choose a file\u{2026}" },
                                        px(36.),
                                        t,
                                    )
                                        .on_click(cx.listener(|this, _, _, cx| this.choose_certificate(cx))),
                                )
                                .when_some(chosen, |d, name| {
                                    d.child(
                                        div()
                                            .font_family(fonts::MONO)
                                            .text_size(px(13.))
                                            .text_color(t.muted)
                                            .child(name),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .mt(px(8.))
                                .text_size(px(13.))
                                .text_color(t.muted)
                                .child("Crake keeps a copy in the system keyring, so you can delete the file."),
                        )
                    }))
            }
            _ => None,
        }
    }
}

/// Where a certificate comes from: the id kept, and its name.
const CERT_FROM: [(&str, &str); 3] = [
    ("pkcs11", "Smart card (PKCS#11)"),
    ("keyring", "System keyring"),
    ("file", "A file"),
];
