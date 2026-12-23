//! New tunnel, step 1: where it connects (name, gateway or OpenVPN
//! profile) and the protocol, with what's Beta and what isn't installed.

use super::*;

impl NewTunnel {
    /// OpenVPN's Profile: OpenVPN 3's profiles to take over, with none, the import button in its
    /// place (design/proposals/openvpn-tunnel.html, 2).
    fn profile_field(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        if self.profiles.is_empty() {
            return div()
                .child(label("Profile"))
                .child(div().flex().child(self.import_button(
                    "Import a .ovpn file\u{2026}",
                    px(40.),
                    t,
                    cx,
                )));
        }
        let options: Vec<(String, String)> = self
            .profiles
            .iter()
            .map(|p| {
                let shown = if self.locked.contains(p) {
                    format!("{p} \u{b7} locked: import its .ovpn file")
                } else {
                    p.clone()
                };
                (p.clone(), shown)
            })
            .collect();
        div().child(label("Profile")).child(
            self.dropdown(
                "profile",
                options,
                self.profile
                    .clone()
                    .unwrap_or_else(|| "Choose\u{2026}".into()),
                None,
                t,
                cx,
                |this, v, cx| this.take_over(v, cx),
            ),
        )
    }

    /// Under OpenVPN's fields: how an import went, or, with no profiles to
    /// take over, where to start.
    fn profile_line(&self, t: &Theme) -> Option<Div> {
        let line = || {
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .mt(px(10.))
                .text_size(px(13.))
                .line_height(px(19.))
        };
        match &self.profile_note {
            Some(import::ProfileNote::Imported(said)) => Some(
                line()
                    .text_color(t.muted)
                    .child(
                        svg()
                            .path("crake/check.svg")
                            .size(px(14.))
                            .text_color(t.muted),
                    )
                    .child(said.clone()),
            ),
            Some(import::ProfileNote::Failed(said)) => {
                Some(line().text_color(t.ink).child(said.clone()))
            }
            None if self.profiles.is_empty() => Some(
                line()
                    .text_color(t.muted)
                    .child("Import the .ovpn file your IT team gave you."),
            ),
            None => None,
        }
    }

    pub(super) fn automatic(&self) -> bool {
        // practices-allow types: automatic is the unsaved protocol token
        self.protocol == "auto"
    }
    pub(super) fn has_gateway_input(&self) -> bool {
        !self.is_link() && !self.openvpn_selected()
    }
    pub(super) fn openvpn_selected(&self) -> bool {
        // practices-allow types: stored protocol token from craked
        self.protocol == "openvpn"
    }
    pub(super) fn shows_name(&self, cx: &Context<Self>) -> bool {
        !self.automatic() || self.custom_name || !self.gateway.read(cx).value().is_empty()
    }

    pub(super) fn server(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let group = self.group_row(t, cx);
        let show_name = self.shows_name(cx);
        let address = match self.protocol {
            _ if self.from_address.shown => self.address_column(t, cx).into_any_element(),
            "openvpn" if self.shows_gateway() => self.kept_gateway(t).into_any_element(),
            "openvpn" => self.profile_field(t, cx).into_any_element(),
            _ => div()
                .child(label("Gateway"))
                .child(field(&self.gateway, true, t))
                .into_any_element(),
        };
        let title = div()
            .min_h(px(34.))
            .flex()
            .items_center()
            .justify_between()
            .child(heading("Where does it connect?"))
            .when(self.imports_in_heading(), |d| {
                d.child(self.import_button("Import .ovpn…", px(30.), t, cx))
            });
        let pair = div()
            .flex()
            .items_start()
            .gap(px(14.))
            .mt(px(16.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(label("Name"))
                    .child(field(&self.name, false, t)),
            )
            .child(div().flex_1().min_w_0().children(group));
        div()
            .child(title)
            .when(!self.is_link(), |d| d.child(div().mt(px(16.)).child(address)))
            .when(self.openvpn_selected(), |d| d.children(self.profile_line(t)))
            .when(!self.from_address.shown, |d| d.child(self.response(t, cx)))
            .when(show_name, |d| d.child(pair))
            .when_some(self.missing(self.protocol), |d, why| {
                d.child(
                    div()
                        .mt(px(10.))
                        .text_size(px(13.))
                        .line_height(px(19.))
                        .text_color(t.ink)
                        .child(why),
                )
            })
            .when(
                self.protocol == "ipsec"
                    && cfg!(target_os = "linux")
                    && self.missing("ipsec").is_some(),
                |d| d.child(self.ipsec_install(t, cx)),
            )
            .when_some(
                families::FAMILIES
                    .iter()
                    .find(|p| p.wire == self.protocol && !self.is_link() && beta(p.wire))
                    // Nothing to try where it can't run.
                    .filter(|p| self.missing(p.wire).is_none())
                    .map(|p| p.name),
                |d, name| {
                    d.child(
                        div()
                            .mt(px(10.))
                            .text_size(px(13.))
                            .line_height(px(19.))
                            .text_color(t.muted)
                            .child(if self.protocol == "ipsec" {
                                "Beta: Crake hasn\u{2019}t been tried against a real IPsec gateway yet. If it doesn\u{2019}t connect, Copy for helpdesk in the sign-in window says why.".to_owned()
                            } else {
                                format!(
                                    "Beta: Crake hasn\u{2019}t been tried against a real {name} gateway yet. openconnect speaks it, so it should work. If it doesn\u{2019}t, Copy for helpdesk in the sign-in window says what happened."
                                )
                            }),
                    )
                },
            )
            .when(self.protocol == "ipsec", |d| d.child(self.ipsec_server(t, cx)))
            .when(self.is_link(), |d| d.child(self.machine_part(t, cx)))
    }

    fn response(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let automatic = self.automatic();
        let found = matches!(self.detect, Detect::Done(Found::AnyConnect { .. }));
        let change = quiet(
            "protocols-more",
            if automatic && !found {
                "Choose protocol…"
            } else {
                "Change protocol…"
            },
            px(30.),
            t,
        )
        .on_click(cx.listener(|this, _, window, cx| this.browse(window, cx)))
        .test_support();
        if matches!(
            self.detect,
            Detect::Done(Found::Unknown | Found::Unreachable)
        ) {
            let down = matches!(self.detect, Detect::Done(Found::Unreachable));
            let explanation = if down {
                "No answer from that gateway. Check the address or choose the protocol your IT team gave you."
            } else {
                "The gateway answered, but not as AnyConnect. Choose the protocol your IT team gave you."
            };
            let actions = div()
                .flex()
                .gap(px(8.))
                .mt(px(12.))
                .when(down, |d| {
                    d.child(
                        quiet("retry-gateway", "Try again", px(30.), t)
                            .on_click(cx.listener(|this, _, _, cx| this.gateway_changed(cx)))
                            .test_support(),
                    )
                })
                .child(change);
            return div()
                .mt(px(12.))
                .p(px(12.))
                .rounded(px(8.))
                .bg(t.warning_soft)
                .child(div().child(explanation))
                .child(actions);
        }
        let invalid = automatic
            && !self.gateway.read(cx).value().trim().is_empty()
            && self.authority(cx).is_none();
        let mut status = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(px(13.))
            .line_height(px(19.))
            .text_color(if invalid { t.danger } else { t.muted });
        let text = match &self.detect {
            _ if !automatic => {
                let family = families::FAMILIES
                    .iter()
                    .find(|f| f.wire == self.protocol)
                    .expect("manual protocols come from the guide");
                if beta(family.wire) && !self.is_link() {
                    format!("{} · Beta", family.name)
                } else {
                    family.name.to_owned()
                }
            }
            _ if invalid => gateway::INVALID.to_owned(),
            Detect::Asking(since) => {
                status = status.child(crate::head::under_way(t.muted, *since));
                asking_said(since.elapsed())
            }
            Detect::Done(Found::AnyConnect { expires, .. }) => {
                status = status.child(
                    svg()
                        .path("crake/check.svg")
                        .size(px(16.))
                        .flex_none()
                        .text_color(t.accent),
                );
                crate::detect::certificate_said(*expires, jiff::Timestamp::now())
            }
            _ => "Enter the gateway address your IT team gave you.".to_owned(),
        };
        div()
            .mt(px(10.))
            .min_h(px(32.))
            .flex()
            .gap(px(8.))
            .items_center()
            .child(status.child(div().flex_1().min_w_0().child(text)))
            .child(change)
    }

    /// "Import .ovpn…" beside the question: only while nothing else is
    /// chosen (ipsec-tunnel.html, 1: with another protocol picked it
    /// pointed at a file that has nothing to do with it), and not where
    /// the Profile field is the import itself.
    fn imports_in_heading(&self) -> bool {
        // The address's field is the import under way.
        if self.from_address.shown {
            return false;
        }
        match self.protocol {
            "auto" => true,
            "openvpn" => self.shows_gateway() || !self.profiles.is_empty(),
            _ => false,
        }
    }

    /// OpenVPN shows the gateway its profile names: imported from a file,
    /// or an OpenVPN tunnel edited without a new one.
    pub(super) fn shows_gateway(&self) -> bool {
        match &self.ovpn {
            Some(o) => o.from_file,
            None => self.editing_protocol == "openvpn",
        }
    }

    /// The profile's gateway: shown, not typed (a surface fill, not an
    /// input); a new .ovpn replaces the profile.
    fn kept_gateway(&self, t: &Theme) -> Div {
        let gateway = self
            .ovpn
            .as_ref()
            .map_or_else(|| self.kept_gateway.clone(), |o| o.remote.clone());
        div().child(label("Gateway")).child(
            div()
                .id("ovpn-gateway")
                .h(px(40.))
                .px(px(12.))
                .flex()
                .items_center()
                .rounded(px(6.))
                .bg(t.surface)
                .font_family(fonts::MONO)
                .text_size(px(14.))
                // practices-allow clip: a long gateway name stays on its line; text only
                .overflow_hidden()
                .whitespace_nowrap()
                .child(gateway)
                .test_support(),
        )
    }

    /// The gateway's sign-in groups to choose from, when it offers more than one.
    fn group_row(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let groups = self.groups();
        // OpenVPN and IPsec have no groups (an IPsec tunnel chosen at a
        // gateway that answered as AnyConnect showed AnyConnect's).
        // Another machine has no gateway of Crake's to offer them.
        let groups = if self.is_link() || self.from_address.shown {
            Vec::new()
        } else {
            groups
        };
        (groups.len() > 1 && !matches!(self.protocol, "openvpn" | "ipsec")).then(|| {
            let options: Vec<(String, String)> =
                groups.iter().map(|g| (g.clone(), g.clone())).collect();
            div()
                .child(label("Group"))
                .child(self.dropdown(
                    "group",
                    options,
                    self.group.clone().unwrap_or_default(),
                    None,
                    t,
                    cx,
                    |this, v, _| this.group = Some(v),
                ))
                .child(
                    div()
                        .mt(px(6.))
                        .text_size(px(13.))
                        .line_height(px(19.))
                        .text_color(t.muted)
                        .child("Ask your IT team if you’re not sure."),
                )
        })
    }
}

/// Not yet tried against a real gateway: shown as Beta.
pub fn beta(protocol: &str) -> bool {
    !protocol.is_empty() && protocol != "auto" && !TRIED.contains(&protocol)
}

/// "Beta": a protocol not yet tried against a real gateway.
pub fn beta_tag(t: &Theme) -> impl IntoElement {
    tag("Beta", t)
}

/// A small grey tag beside a name.
pub(super) fn tag(text: &'static str, t: &Theme) -> impl IntoElement {
    div()
        .px(px(6.))
        .rounded(px(4.))
        .bg(t.surface)
        .text_size(px(12.))
        .line_height(px(17.))
        .text_color(t.muted)
        .child(text)
}

/// After this long asking, the line says for how long.
pub(super) const SAY_SECONDS_AFTER: std::time::Duration = std::time::Duration::from_secs(2);

/// "Asking the gateway…", and after a moment for how long, so a slow
/// gateway reads as still being asked, not stuck.
pub(super) fn asking_said(asked: std::time::Duration) -> String {
    if asked < SAY_SECONDS_AFTER {
        "Asking the gateway\u{2026}".into()
    } else {
        format!(
            "Asking the gateway\u{2026} {} s",
            crate::head::second_counted(asked)
        )
    }
}
