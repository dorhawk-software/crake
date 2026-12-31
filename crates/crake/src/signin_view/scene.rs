//! F1: the landmark stays still while the object on the left changes.
use super::*;
use gpui_kit::{AnimationExt as _, Rgba};

const FLIGHT: Duration = Duration::from_millis(2400);
const FADE: f32 = 0.18;
const DISTANCE: f32 = 70.;
const START: f32 = 114.;
const CENTER: f32 = 48.;
const RADIUS: f32 = 3.;
const FAINT: f32 = 0.55;
/// The drawings leave this much empty above their objects; it is cut off.
const SKY: f32 = 20.;

fn layer(name: &'static str, color: Rgba) -> impl IntoElement {
    svg()
        .absolute()
        .inset_0()
        .size_full()
        .path(name)
        .text_color(color)
}

impl SignIn {
    pub(super) fn landscape(&self, t: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let failed = matches!(self.stage, Stage::Failed { .. });
        let moving = matches!(
            self.stage,
            Stage::Browser { .. } | Stage::Reaching | Stage::SigningIn | Stage::Connecting
        );
        let mut gate = div()
            .absolute()
            .left(px(198.))
            .top(px(22.))
            .size(px(64.))
            .child(layer("crake/signin-gate-tint.svg", t.accent_soft))
            .child(layer("crake/signin-gate-outline.svg", t.ink));
        gate = if self.stage.trust_question() {
            gate.child(layer("crake/signin-unknown-outline.svg", t.ink))
        } else {
            gate.child(layer("crake/signin-lock-paper.svg", t.panel))
                .child(layer("crake/signin-lock-teal.svg", t.accent))
        };
        let mut picture = div()
            .absolute()
            .top(px(-SKY))
            .w(px(298.))
            .h(px(96.))
            .child(layer("crake/signin-land-fine.svg", t.line_strong))
            .child(layer("crake/signin-land-teal.svg", t.accent))
            .child(layer("crake/signin-land-outline.svg", t.ink))
            .child(crate::motion::turns(
                ("scene", self.stage.step()),
                self.stage.object(t),
                window,
                cx,
            ))
            .child(
                gate.with_spring("gateway-fade", crate::motion::toward(failed), |gate, p| {
                    gate.opacity(1. - p.0 * (1. - FAINT))
                }),
            );
        if failed {
            picture = picture
                .child(layer("crake/signin-break-path.svg", t.muted))
                .child(layer("crake/signin-break-danger.svg", t.danger));
        } else {
            picture = picture.child(layer("crake/signin-line-path.svg", t.muted));
        }
        if moving {
            let clock = crate::motion::enabled(cx).then_some(self.reaching_since);
            picture = picture.child(flight(clock, t.accent));
        }
        div()
            .relative()
            .flex_none()
            .w(px(298.))
            .h(px(70.))
            .mb(px(12.))
            .overflow_hidden()
            .child(picture)
    }
}

impl Stage {
    fn trust_question(&self) -> bool {
        let Self::Asking(prompt) = self else {
            return false;
        };
        match prompt.ask {
            Ask::TrustServer { .. } => true,
            #[cfg(unix)]
            Ask::OpenPage(_) => true,
            _ => false,
        }
    }

    fn object(&self, t: &Theme) -> Div {
        let item = div().absolute().left(px(36.)).top(px(16.)).size(px(64.));
        match self {
            Self::Browser { .. } => browser(item, t),
            Self::Asking(p) => prompt(item, p, t),
            _ => {
                let computer = computer(item, t);
                if *self == Self::Up {
                    computer.child(layer("crake/signin-done-teal.svg", t.accent))
                } else {
                    computer
                }
            }
        }
    }
}

fn computer(item: Div, t: &Theme) -> Div {
    item.child(layer("crake/signin-retry-paper.svg", t.panel))
        .child(layer("crake/signin-retry-tint.svg", t.accent_soft))
        .child(layer("crake/signin-retry-outline.svg", t.ink))
}

fn browser(item: Div, t: &Theme) -> Div {
    item.child(layer("crake/signin-browser-paper.svg", t.panel))
        .child(layer("crake/signin-browser-tint.svg", t.accent_soft))
        .child(layer("crake/signin-browser-outline.svg", t.ink))
        .child(layer("crake/signin-browser-teal.svg", t.accent))
}

fn prompt(item: Div, p: &Prompt, t: &Theme) -> Div {
    match &p.ask {
        #[cfg(unix)]
        Ask::OpenPage(_) => browser(item, t),
        Ask::TrustServer { .. } | Ask::CertificatePassword { .. } => item
            .child(layer("crake/signin-certificate-paper.svg", t.panel))
            .child(layer("crake/signin-certificate-outline.svg", t.ink))
            .child(layer("crake/signin-seal-paper.svg", t.panel))
            .child(layer("crake/signin-seal-outline.svg", t.ink)),
        _ if question::is_code(p) => {
            let marks = if code::six_digits(p) {
                "crake/signin-code-teal.svg"
            } else {
                "crake/signin-eight-teal.svg"
            };
            item.child(layer("crake/signin-code-paper.svg", t.panel))
                .child(layer("crake/signin-code-tint.svg", t.accent_soft))
                .child(layer("crake/signin-code-outline.svg", t.ink))
                .child(layer(marks, t.accent))
        }
        _ if crate::signin::asks_password(p) => item
            .child(layer("crake/signin-password-paper.svg", t.panel))
            .child(layer("crake/signin-password-outline.svg", t.ink))
            .child(layer("crake/signin-password-teal.svg", t.accent)),
        _ => computer(item, t),
    }
}

fn flight(clock: Option<std::time::Instant>, mut ink: Rgba) -> impl IntoElement {
    gpui_kit::canvas(
        |_, _, _| {},
        move |bounds, _, w, _| {
            let mut x = START;
            if let Some(clock) = clock {
                let phase = (clock.elapsed().as_secs_f32() / FLIGHT.as_secs_f32()).fract();
                x += DISTANCE * ease(phase);
                ink.a *= ease(phase.min(1. - phase) / FADE);
                w.request_animation_frame();
            }
            if let Some(dot) = crate::chart::circle(
                f32::from(bounds.left()) + x,
                f32::from(bounds.top()) + CENTER,
                RADIUS,
                None,
            ) {
                w.paint_path(dot, ink);
            }
        },
    )
    .absolute()
    .inset_0()
}

/// CSS ease-in-out, with control points (.42, 0), (.58, 1).
pub(super) fn ease(x: f32) -> f32 {
    const CONTROL: f32 = 0.42;
    const THREE: f32 = 3.;
    const STEPS: usize = 12;
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..STEPS {
        let t = (lo + hi) / 2.;
        let u = 1. - t;
        if THREE * u * t * (u * CONTROL + t * (1. - CONTROL)) + t * t * t < x {
            lo = t
        } else {
            hi = t
        }
    }
    hi * hi * (THREE - 2. * hi)
}
