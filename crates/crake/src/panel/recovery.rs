//! Keep the remedy with its cause even after the desktop alert goes away.
use super::*;
use crate::client::Tunnel;
use crake_proto::{TunnelState, trouble};
use paths::{Kind, Paths};

const PRESSED: f32 = 0.8;
struct Problem {
    title: String,
    description: String,
    button_label: &'static str,
    kind: Kind,
    follow_up: bool,
}

fn affected(tunnel: &Tunnel) -> String {
    let name = &tunnel.display;
    match tunnel.hosts {
        0 => format!("Sites that need {name} may be unreachable."),
        1 => format!("One host needs {name}."),
        n => format!("{n} hosts need {name}."),
    }
}

fn problem(tunnel: &Tunnel) -> Problem {
    let name = &tunnel.display;
    let why = &tunnel.why;
    if why.starts_with(trouble::SIGN_IN_RAN_OUT) || why.starts_with(trouble::EXPIRED) {
        return Problem {
            title: format!("{name} sign-in expired."),
            description: affected(tunnel),
            button_label: "Sign in",
            kind: Kind::Lock,
            follow_up: false,
        };
    }
    if why.starts_with(trouble::SIGN_IN_REFUSED) {
        return Problem {
            title: format!("{name} didn’t accept the sign-in."),
            description: "The tunnel is off. Check which account you used.".into(),
            button_label: "Try again",
            kind: Kind::Lock,
            follow_up: true,
        };
    }
    if why.starts_with(trouble::GATEWAY_ENDED) {
        return Problem {
            title: format!("{name} stopped."),
            description: "The gateway closed the connection.".into(),
            button_label: "Switch on",
            kind: Kind::Stopped,
            follow_up: false,
        };
    }
    Problem {
        title: format!("{name} stopped."),
        description: format!(
            "{}. {}",
            crate::model::trouble_words(tunnel),
            affected(tunnel)
        ),
        button_label: "Try again",
        kind: Kind::Stopped,
        follow_up: true,
    }
}

impl Panel {
    pub(super) fn recovery(
        &self,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        model
            .tunnels
            .iter()
            .enumerate()
            .filter_map(|(i, tunnel)| match tunnel.is() {
                TunnelState::Trouble => Some(self.stopped(i, tunnel, t, cx)),
                TunnelState::Connecting if !crate::model::reconnecting(tunnel) => {
                    let name = tunnel.name.clone();
                    Some(
                        div()
                            .mx(px(16.))
                            .mb(px(10.))
                            .p(px(12.))
                            .rounded(px(8.))
                            .bg(t.surface)
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(format!("Connecting to {}…", tunnel.display)),
                            )
                            .child(
                                button(("cancel-connect", i), "Cancel", t)
                                    .px(px(10.))
                                    .h(px(30.))
                                    .keys()
                                    .on_click(cx.listener(move |this, _, _, _| {
                                        this.send(Request::Switch(name.clone(), false))
                                    }))
                                    .test_support(),
                            )
                            .into_any_element(),
                    )
                }
                _ => None,
            })
            .collect()
    }

    fn stopped(&self, i: usize, tunnel: &Tunnel, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let issue = problem(tunnel);
        let name = tunnel.name.clone();
        let off = name.clone();
        let mut actions =
            div().flex().flex_wrap().gap(px(8.)).child(
                div()
                    .id(("reconnect", i))
                    .keys()
                    .h(px(30.))
                    .min_w(px(84.))
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.accent_ink)
                    .cursor_pointer()
                    .active(|s| s.opacity(PRESSED))
                    .feedback()
                    .fill(t.accent, t.ink)
                    .child(issue.button_label)
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.send(Request::Switch(name.clone(), true))
                    }))
                    .test_support(),
            );
        if issue.follow_up {
            actions = actions
                .mt(px(8.))
                .child(
                    button(("diagnostics", i), "Diagnostics", t)
                        .h(px(30.))
                        .px(px(10.))
                        .keys()
                        .on_click(cx.listener(|this, _, _, _| this.send(Request::Diagnostics)))
                        .test_support(),
                )
                .child(
                    button(("leave-off", i), "Leave off", t)
                        .h(px(30.))
                        .px(px(10.))
                        .keys()
                        .on_click(cx.listener(move |this, _, _, _| {
                            this.send(Request::DismissTrouble(off.clone()))
                        }))
                        .test_support(),
                );
        }
        let notice = self.incident(i, issue, actions, cx);
        crate::motion::arrives(("trouble-notice", i), notice).into_any_element()
    }

    pub(super) fn retry_notice(
        &self,
        i: usize,
        description: String,
        actions: Div,
        cx: &mut Context<Self>,
    ) -> Div {
        let name = &self.model.read(cx).tunnels[i].display;
        let issue = Problem {
            title: format!("{name} lost its gateway."),
            description,
            button_label: "",
            kind: Kind::Retry,
            follow_up: false,
        };
        self.incident(i, issue, actions, cx)
    }

    fn incident(&self, i: usize, issue: Problem, actions: Div, cx: &mut Context<Self>) -> Div {
        let t = &Theme::current(cx);
        let paths = self.impact(i, issue.kind, cx);
        let (control, art) = paths.map(|p| p.controls(i, t, cx)).unzip();
        let title = div().font_weight(FontWeight::SEMIBOLD).child(issue.title);
        let text = div()
            .min_w_0()
            .flex_1()
            .child(title)
            .child(
                div()
                    .mt(px(4.))
                    .mb(px(4.))
                    .text_size(px(13.))
                    .line_height(px(18.))
                    .child(issue.description),
            )
            .children(control.map(|link| div().flex().child(link)));
        let brief = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(issue.kind.mini(i, t, cx))
            .child(text);
        let row = if issue.follow_up {
            div().child(brief).child(actions)
        } else {
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(brief)
                .child(actions)
        };
        let mut notice = div()
            .mx(px(16.))
            .mb(px(10.))
            .rounded(px(8.))
            .p(px(12.))
            .bg(t.surface);
        if issue.kind != Kind::Retry {
            notice = notice
                .bg(t.warning_soft)
                .border_1()
                .border_color(t.warning_line)
        }
        notice.child(row).children(art)
    }

    fn impact(&self, i: usize, kind: Kind, cx: &gpui_kit::App) -> Option<Paths> {
        let model = self.model.read(cx);
        let tunnel = &model.tunnels[i];
        let note = match kind {
            Kind::Retry => "Crake is retrying".into(),
            Kind::Lock => "Sign in to continue".into(),
            _ => match tunnel.hosts {
                0 => "Off".into(),
                1 => "1 host waiting".into(),
                n => format!("{n} hosts waiting"),
            },
        };
        model
            .tunnels
            .iter()
            .find(|other| other.is() == TunnelState::Connected)
            .map(|other| Paths {
                disclosure_id: paths::DisclosureId(format!("incident:{}:{kind:?}", tunnel.name)),
                kind,
                upper_label: tunnel.display.clone(),
                lower_label: other.display.clone(),
                upper_note: note,
                lower_note: "Still connected".into(),
                endpoint_label: String::new(),
            })
    }
}
