//! E1's connection path. Only an established tunnel lights the second leg.
use super::*;
use crate::model::machine;
use crake_proto::TunnelState;
use gpui_kit::{Rgba, relative};

const PASS: Duration = Duration::from_millis(2800);
const FADE: f32 = 0.15;
const STILL: f32 = 0.45;
const DIM: f32 = 0.45;
const HALF: f32 = 0.5;

#[derive(Debug, PartialEq)]
enum Failure {
    NoReply,
    Other,
}

impl Failure {
    fn explanation(tunnel: &Tunnel) -> String {
        if tunnel.why.is_empty() {
            return format!("Crake couldn’t connect to {}.", tunnel.display);
        }
        match Self::from_message(&tunnel.why) {
            Self::NoReply => "No answer from the gateway. Check your internet connection and the gateway address, then try again.".into(),
            Self::Other => tunnel.why.clone(),
        }
    }

    fn from_message(message: &str) -> Self {
        // manager/tunnels.rs appends only openconnect's last line. An
        // authentication timeout says nothing about reachability.
        const EXIT: &str = "openconnect exited with ";
        const CONNECT: &str = ". Failed to connect to ";
        const TIMEOUT: [&str; 2] = [": Connection timed out", ": Operation timed out"];
        if message.starts_with(EXIT)
            && message.contains(CONNECT)
            && TIMEOUT.iter().any(|suffix| message.ends_with(suffix))
        {
            Self::NoReply
        } else {
            Self::Other
        }
    }
}

impl TunnelDetail {
    pub(super) fn path(&self, tunnel: &Tunnel, t: &Theme, cx: &mut Context<Self>) -> Div {
        let live = tunnel.is() == TunnelState::Connected;
        let waiting = tunnel.is() == TunnelState::Connecting;
        let through = machine::machine(tunnel).map_or_else(|| tunnel.gateway.clone(), |m| m.0);
        let address = if live && !tunnel.address.is_empty() {
            tunnel.address.clone()
        } else {
            "No tunnel address".into()
        };
        let network = if live {
            "Internal network"
        } else {
            "Not connected"
        };
        let broken = tunnel.is() == TunnelState::Trouble
            && Failure::from_message(&tunnel.why) == Failure::NoReply;
        let since = self.started.elapsed().as_secs_f32() / PASS.as_secs_f32();
        let moving = crate::motion::enabled(cx);
        let track = Track {
            live,
            broken,
            waiting,
            phase: moving.then_some(Phase(since)),
        };
        div()
            .mt(px(8.))
            .mb(px(16.))
            .relative()
            .flex()
            .child(station(
                picture(Place::Computer, true, t),
                "This computer",
                address,
                t.muted,
            ))
            .child(station(
                picture(Place::Gateway, live || waiting, t),
                facts::place_label(tunnel),
                through,
                t.muted,
            ))
            .child(station(
                picture(Place::Office, live, t),
                &tunnel.display,
                network.into(),
                t.muted,
            ))
            .child(track.draw(false, t))
            .child(track.draw(true, t))
    }

    pub(super) fn note(&self, tunnel: &Tunnel, t: &Theme, cx: &mut Context<Self>) -> Div {
        let trouble = tunnel.is() == TunnelState::Trouble;
        let words = match tunnel.is() {
            TunnelState::Connected => return div(),
            TunnelState::Connecting if machine::waits(tunnel).is_some() => return div(),
            TunnelState::Connecting => format!("Crake is connecting to {}.", tunnel.display),
            TunnelState::Off if tunnel.why.is_empty() => {
                format!("Nothing goes through {} while it’s off.", tunnel.display)
            }
            TunnelState::Trouble => Failure::explanation(tunnel),
            _ => tunnel.why.clone(),
        };
        div()
            .mb(px(12.))
            .py(px(12.))
            .px(px(16.))
            .rounded(px(8.))
            // practices-allow pop: the whole connection summary fades with motion::turns
            .bg(if trouble { t.warning_soft } else { t.surface })
            .flex()
            .items_center()
            .gap(px(12.))
            .child(div().flex_1().min_w_0().child(words))
            .when(trouble, |d| {
                d.child(
                    hosts::row_button("retry", "Try again", t)
                        .bg(t.accent)
                        .text_color(t.accent_ink)
                        .keys()
                        .on_click(cx.listener(|this, _, _, _| {
                            this.ask(Request::Switch(this.tunnel.clone(), true))
                        }))
                        .test_support(),
                )
            })
    }
}

#[derive(Clone, Copy)]
enum Place {
    Computer,
    Gateway,
    Office,
}

fn picture(place: Place, lit: bool, t: &Theme) -> Div {
    let layer = |path: &'static str, color: Rgba| {
        svg()
            .absolute()
            .inset_0()
            .size_full()
            .path(path)
            .text_color(color)
    };
    let tint = div().absolute().bg(t.accent_soft);
    let (wash, ink, detail) = match place {
        Place::Computer => (
            tint.left(px(22.)).top(px(21.)).w(px(68.)).h(px(32.)),
            "crake/detail-computer.svg",
            "crake/detail-pulse.svg",
        ),
        Place::Gateway => (
            tint.left(px(29.)).top(px(19.)).w(px(54.)).h(px(47.)),
            "crake/detail-gateway.svg",
            "crake/detail-lock.svg",
        ),
        Place::Office => (
            tint.left(px(29.)).top(px(11.)).w(px(35.)).h(px(55.)),
            "crake/detail-office.svg",
            "crake/detail-trees.svg",
        ),
    };
    div()
        .relative()
        .w(px(112.))
        .h(px(80.))
        // practices-allow pop: the whole connection summary fades with motion::turns
        .opacity(if lit { 1. } else { DIM })
        .child(
            div()
                .absolute()
                .top(px(69.))
                .left(px(5.))
                .right(px(5.))
                .h(px(1.))
                .bg(t.line_strong),
        )
        .child(wash)
        .child(layer(ink, t.ink))
        .when(matches!(place, Place::Gateway), |d| {
            d.child(layer("crake/detail-paper.svg", t.panel))
        })
        .child(layer(detail, t.accent))
}

fn station(picture: Div, title: &str, caption: String, muted: Rgba) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .items_center()
        .child(picture)
        .child(
            div()
                .max_w_full()
                .truncate()
                .font_weight(FontWeight::BOLD)
                .child(title.to_owned()),
        )
        .child(
            div()
                .max_w_full()
                .truncate()
                .text_size(px(13.))
                .line_height(px(19.))
                .text_color(muted)
                .child(caption),
        )
}

const THIRD: f32 = 1. / 3.;
const DASH: f32 = 4.;
const RADIUS: f32 = 3.;

#[derive(Clone, Copy)]
struct Phase(f32);
#[derive(Clone, Copy, PartialEq)]
enum Line {
    Live,
    Idle,
    Broken,
}

struct Track {
    live: bool,
    broken: bool,
    waiting: bool,
    phase: Option<Phase>,
}

impl Track {
    fn draw(&self, second: bool, t: &Theme) -> Div {
        let live = self.live;
        let broken = self.broken && !second;
        let active = live || (self.waiting && !second);
        let phase = self
            .phase
            .map(|p| Phase((p.0 + if second { HALF } else { 0. }).fract()));
        let style = if live {
            Line::Live
        } else if broken {
            Line::Broken
        } else {
            Line::Idle
        };
        let line = Self::line(style, active.then_some(phase), t);
        frame(second, style, line, t.danger)
    }

    fn line(style: Line, dot_phase: Option<Option<Phase>>, t: &Theme) -> impl IntoElement {
        let live = style == Line::Live;
        let broken = style == Line::Broken;
        let (edge, accent) = (t.line_strong, t.accent);
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let width = f32::from(bounds.size.width);
                let mut x = 0.;
                let middle = bounds.center().y;
                while x < width {
                    if !broken || (x - width * HALF).abs() > DASH * 2. {
                        let part = if live { width } else { DASH.min(width - x) };
                        window.paint_quad(gpui_kit::fill(
                            gpui_kit::Bounds::new(
                                gpui_kit::point(bounds.left() + px(x), middle - px(1.)),
                                gpui_kit::size(px(part), px(2.)),
                            ),
                            edge,
                        ));
                        if live {
                            break;
                        }
                    }
                    x += DASH * 2.;
                }
                if let Some(phase) = dot_phase {
                    dot(bounds, phase, accent, window);
                }
            },
        )
        .absolute()
        .inset_0()
    }
}

fn frame(second: bool, style: Line, line: impl IntoElement, danger: Rgba) -> Div {
    div()
        .absolute()
        .top(px(31.))
        .h(px(20.))
        // practices-allow pop: each leg occupies a fixed position
        .left(relative(if second { HALF } else { THIRD * HALF }))
        .w(relative(THIRD))
        .px(px(56.))
        .child(
            div()
                .relative()
                .h_full()
                .flex()
                .justify_center()
                .child(line)
                .when(style == Line::Broken, |d| {
                    d.child(
                        svg()
                            .path("crake/close.svg")
                            .size(px(20.))
                            .text_color(danger),
                    )
                }),
        )
}
fn dot(
    bounds: gpui_kit::Bounds<gpui_kit::Pixels>,
    phase: Option<Phase>,
    mut color: Rgba,
    window: &mut Window,
) {
    let mut at = STILL;
    if let Some(Phase(p)) = phase {
        at = (1. - (p * std::f32::consts::PI).cos()) * HALF;
        color.a *= (p.min(1. - p) / FADE).min(1.);
        window.request_animation_frame();
    }
    let center =
        f32::from(bounds.left()) + RADIUS + (f32::from(bounds.size.width) - 2. * RADIUS) * at;
    if let Some(circle) = crate::chart::circle(center, bounds.center().y.into(), RADIUS, None) {
        window.paint_path(circle, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_reported_timeout_breaks_the_gateway_leg() {
        for message in [
            "openconnect exited with exit status: 1. Failed to connect to vpn.acme.example:443: Connection timed out",
            "openconnect exited with exit status: 1. Failed to connect to vpn.acme.example:443: Operation timed out",
        ] {
            assert_eq!(
                Failure::from_message(message),
                Failure::NoReply,
                "{message}"
            );
        }
        for message in [
            crake_proto::trouble::SIGN_IN_REFUSED,
            crake_proto::trouble::GATEWAY_ENDED,
            "openconnect exited with exit status: 1. Failed to connect to vpn.acme.example:443: Connection refused",
            "openconnect exited with exit status: 1. Authentication timed out",
            "",
        ] {
            assert_eq!(Failure::from_message(message), Failure::Other, "{message}");
        }
    }
}
