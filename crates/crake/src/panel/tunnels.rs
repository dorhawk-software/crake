//! The panel's tunnels: each with its switch, state and who decides.

use super::*;

impl Panel {
    pub(super) fn tunnels(
        &self,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        // Never empty: with no tunnel the panel shows `first_run` instead.
        let mut list = section("Tunnels", t).mt(px(6.));
        let browsers = browser_notice(model, &cx.global::<crate::prefs::Prefs>().dismissed);
        for (i, tunnel) in model.tunnels.iter().enumerate() {
            let on = matches!(tunnel.state.as_str(), "connected" | "connecting");
            let name = tunnel.name.clone();
            // With a line under it, the row keeps to its top
            // (another-machine/prototype.html, `.tun.two-line`).
            let two_lines = crate::model::machine::need(tunnel).is_some();
            let waits = crate::model::machine::waits(tunnel);
            let stopped = waits == Some(crate::model::machine::Waits::Stopped);
            list = list.child(
                div()
                    .flex()
                    .when(two_lines, |d| d.items_start())
                    .when(!two_lines, |d| d.items_center())
                    .gap(px(12.))
                    .py(px(9.))
                    .px(px(18.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(crate::motion::inked(
                                        ("tunnel-name", i),
                                        on,
                                        crate::motion::Inks {
                                            off: t.muted,
                                            on: t.ink,
                                        },
                                        div()
                                            .text_size(px(15.))
                                            .font_weight(FontWeight::BOLD)
                                            .child(tunnel.display.clone()),
                                    ))
                                    .child(self.state_line(i, tunnel, t))
                                    // Stopped on its own: seen, it's plain Off
                                    // (design/proposals/dismiss-trouble.html, A).
                                    .when(tunnel.state == "trouble", |row| {
                                        let seen = Request::DismissTrouble(tunnel.name.clone());
                                        row.child(dismiss(i, seen, t, cx))
                                    })
                                    // Its container stopped: seen, it's off
                                    // (another-machine/prototype.html).
                                    .when(stopped, |row| {
                                        let seen = Request::Switch(tunnel.name.clone(), false);
                                        row.child(dismiss(i, seen, t, cx))
                                    })
                                    .when(tunnel.managed, |row| {
                                        row.child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(4.))
                                                .px(px(7.))
                                                .py(px(1.))
                                                .rounded(px(4.))
                                                .bg(t.surface)
                                                .text_size(px(12.))
                                                .line_height(px(16.))
                                                .text_color(t.muted)
                                                .child(
                                                    svg()
                                                        .path("crake/lock.svg")
                                                        .size(px(12.))
                                                        .text_color(t.muted),
                                                )
                                                .child("Managed"),
                                        )
                                    }),
                            )
                            .child(profile_line(tunnel, t))
                            .children(need_line(tunnel, t.ink))
                            .when(stopped, |d| {
                                d.child(start_it(i, tunnel.name.clone(), t, cx))
                            }),
                    )
                    .child(
                        switch(("switch", i), on, t)
                            // practices-allow pop: the panel refits its window for the row's second line
                            .when(two_lines, |s| s.mt(px(9.)))
                            .keys()
                            .on_click(cx.listener(move |this, _, _, _| {
                                this.send(Request::Switch(name.clone(), !on));
                            }))
                            .test_support(),
                    ),
            );
            // Said openly, under the tunnel, until the user has read it
            // (design/proposals/anyconnect-notice.html).
            if cx
                .global::<crate::prefs::Prefs>()
                .acting_as(&tunnel.name, &tunnel.gateway)
                .is_some()
            {
                let key = format!("anyconnect:{}", tunnel.name);
                let d = &tunnel.display;
                list = list.child(
                    div()
                        .mx(px(18.))
                        .mb(px(8.))
                        .px(px(12.))
                        .py(px(10.))
                        .rounded(px(8.))
                        .bg(t.surface)
                        .flex()
                        .items_start()
                        .gap(px(12.))
                        .text_size(px(13.))
                        .child(div().flex_1().min_w_0().child(format!(
                            "Crake introduces itself to {d} as Cisco AnyConnect, because {d}\u{2019}s gateway only lets AnyConnect in."
                        )))
                        .child(
                            crate::controls::notice_box(("got-it", i), "Got it", t.line, t)
                                .keys()
                                .on_click(cx.listener(move |this, _, _, _| {
                                    this.send(Request::Dismiss(key.clone()));
                                }))
                                .test_support(),
                        ),
                );
            }
            // Browsers that look names up themselves, under the first
            // tunnel that learns (design/proposals/browser-dns.html, A).
            if let Some((at, names, text)) = &browsers
                && *at == i
            {
                let keys: Vec<String> = names.iter().map(|n| browser_key(n)).collect();
                list = list.child(
                    div()
                        .id("browser-dns")
                        .mx(px(18.))
                        .mb(px(8.))
                        .px(px(12.))
                        .py(px(10.))
                        .rounded(px(8.))
                        .bg(t.surface)
                        .flex()
                        .items_start()
                        .gap(px(12.))
                        .text_size(px(13.))
                        .child(div().flex_1().min_w_0().child(text.clone()))
                        .child(
                            crate::controls::notice_box("browser-dns-got-it", "Got it", t.line, t)
                                .keys()
                                .on_click(cx.listener(move |this, _, _, _| {
                                    for key in &keys {
                                        this.send(Request::Dismiss(key.clone()));
                                    }
                                }))
                                .test_support(),
                        )
                        .test_support(),
                );
            }
        }
        list
    }
}

/// A tunnel that stopped on its own, seen: it's plain Off
/// (design/proposals/dismiss-trouble.html, A; a word, not an ×, which
/// could read as removing the tunnel).
fn dismiss(i: usize, seen: Request, t: &Theme, cx: &mut Context<Panel>) -> impl IntoElement {
    div()
        .id(("dismiss", i))
        .flex_none()
        .px(px(7.))
        .py(px(1.))
        .rounded(px(5.))
        .border_1()
        .border_color(t.line)
        .bg(t.surface)
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(t.ink)
        .cursor_pointer()
        .hover(|d| d.border_color(t.muted))
        .child("Dismiss")
        .keys()
        .on_click(cx.listener(move |this, _, _, _| {
            this.send(seen.clone());
        }))
        .test_support()
}

/// A stopped container's Start it, under the line that says so
/// (another-machine/prototype.html, `.box.s`; G: the app can start a
/// container, never a virtual machine).
fn start_it(i: usize, name: String, t: &Theme, cx: &mut Context<Panel>) -> impl IntoElement {
    div().mt(px(6.)).mb(px(2.)).ml(px(21.)).flex().child(
        div()
            .id(("start-it", i))
            .h(px(30.))
            .px(px(11.))
            .flex()
            .flex_none()
            .items_center()
            .border_1()
            .border_color(t.line)
            .rounded(px(6.))
            .bg(t.panel)
            .text_color(t.ink)
            .text_size(px(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .whitespace_nowrap()
            .cursor_pointer()
            .hover(|b| b.border_color(t.muted))
            .child("Start it")
            .keys()
            .on_click(cx.listener(move |this, _, _, _| {
                this.send(Request::StartMachine(name.clone()));
            }))
            .test_support(),
    )
}

/// Who decides, and what's allowed (DESIGN.md: policy is visible); a full
/// tunnel says it in ink. A tunnel through another machine ends it with
/// the machine, unless the line under it names it
/// (design/proposals/through-a-machine.html, M).
fn profile_line(tunnel: &crate::client::Tunnel, t: &Theme) -> Div {
    let (icon, mut text, color) = if tunnel.managed {
        let icon = if tunnel.full_tunnel {
            "crake/block.svg"
        } else {
            "crake/shield-small.svg"
        };
        let color = if tunnel.full_tunnel { t.ink } else { t.muted };
        (icon, tunnel.policy.clone(), color)
    } else {
        // The mode as New tunnel names it.
        // practices-allow types: the tunnel's own settings, as craked's API carries them
        let mode = tunnel.own.get("mode").map_or("learn", String::as_str);
        (
            "crake/person.svg",
            format!("Your profile · {}", crate::new_tunnel::mode_name(mode)),
            t.muted,
        )
    };
    let said = match crate::model::machine::named_in_profile(tunnel) {
        Some(machine) => {
            text += &format!(" \u{b7} in {}", machine.0);
            crate::said::said(&text).about(&machine.0)
        }
        None => crate::said::said(&text),
    };
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .mt(px(2.))
        .text_size(px(13.))
        .text_color(color)
        .child(svg().path(icon).size(px(15.)).flex_none().text_color(color))
        .child(div().min_w_0().truncate().child(said))
}

/// What the person can do about a tunnel through another machine that
/// waits there, naming the machine (another-machine/prototype.html,
/// `.need`: under the profile line, from its text).
fn need_line(tunnel: &crate::client::Tunnel, ink: gpui_kit::Rgba) -> Option<impl IntoElement> {
    let need = crate::model::machine::need(tunnel)?;
    Some(
        div()
            .id(gpui_kit::ElementId::Name(need.words.clone().into()))
            .mt(px(2.))
            .ml(px(21.))
            .text_size(px(13.))
            .line_height(px(19.))
            .text_color(ink)
            .child(crate::said::said(&need.words).about(&need.machine.0))
            // Found by its words in tests.
            .test_support(),
    )
}

impl Panel {
    /// A tunnel's state beside its name; a tunnel that lost its gateway
    /// wears the dashed head, under way (ink, not teal: a reconnect isn't
    /// Crake's decision).
    fn state_line(
        &self,
        i: usize,
        tunnel: &crate::client::Tunnel,
        t: &Theme,
    ) -> impl IntoElement + use<> {
        let alarm = tunnel.state == "trouble" || (tunnel.state == "connected" && tunnel.dns_down);
        let inks = crate::motion::Inks {
            off: t.muted,
            on: t.danger,
        };
        let line = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .when(under_way(tunnel), |d| {
                d.child(crate::head::under_way(t.ink, self.motion.opened))
            })
            .text_size(px(13.))
            .child(tunnel_state(tunnel));
        crate::motion::inked(("tunnel-state", i), alarm, inks, line)
    }
}

/// What "Got it" remembers for a browser's notice.
fn browser_key(name: &str) -> String {
    format!("browser-dns:{name}")
}

/// The notice about browsers that look names up themselves: under the
/// first connected tunnel that learns, naming the browsers not dismissed
/// yet. Its tunnel's place in the list, the browsers, and what it says.
pub(super) fn browser_notice(
    model: &Model,
    dismissed: &std::collections::BTreeSet<String>,
) -> Option<(usize, Vec<String>, String)> {
    let names: Vec<String> = model
        .own_dns_browsers
        .iter()
        .filter(|n| !dismissed.contains(&browser_key(n)))
        .cloned()
        .collect();
    // A tunnel that learns: a full tunnel sends every name through it anyway.
    let at = model
        .tunnels
        .iter()
        .position(|t| t.state == "connected" && !t.full_tunnel)?;
    let d = &model.tunnels[at].display;
    let (verb, whose) = match names.as_slice() {
        [] => return None,
        [one] => ("looks names up itself", format!("{one}\u{2019}s")),
        _ => ("look names up themselves", "their".to_owned()),
    };
    let who = crate::browser_dns::and_list(&names);
    let text = format!(
        "{who} {verb} (DNS over HTTPS), so the first visit there to a site only {d} knows waits a few seconds. Turning DNS over HTTPS off in {whose} settings fixes it."
    );
    Some((at, names, text))
}

/// Under way, though not Crake's doing: reconnecting, or a container
/// starting (the dashed head).
fn under_way(tunnel: &crate::client::Tunnel) -> bool {
    crate::model::reconnecting(tunnel)
        || crate::model::machine::waits(tunnel) == Some(crate::model::machine::Waits::Starting)
}
