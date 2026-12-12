//! No tunnel yet (design/proposals/panel-no-tunnels.html, B): nothing to
//! chart or report, so the panel shows the bird, one sentence and the way
//! to add a tunnel. The bird peeks out of the grass now and then, looks
//! left and right for a tunnel, finds none and settles back
//! (design/proposals/first-run-bird.html, B, chosen by the user: again
//! and again, after a pause that's different each time). Still with
//! reduce motion on. The bird stands between two tufts, cut by the ground
//! (design/proposals/first-run-grass.html, A, chosen by the user
//! 2026-12-01; until then the grass lay over its chest and its base lifted
//! off the ground).

use std::time::{Duration, Instant};

use gpui_kit::{Task, Transformation, point, size};

use super::*;

/// The icon's size, and the drawing's (its viewBox, 24 units).
const BIRD: f32 = 56.;
const UNITS: f32 = 24.;
/// One peek, as in the mockup.
const PEEK: Duration = Duration::from_millis(2800);
/// The first one, a moment after the panel opens.
const FIRST: Duration = Duration::from_millis(600);
/// Between peeks: at least this long, and up to this much more.
const PAUSE: Duration = Duration::from_secs(3);
const PAUSE_MORE_MS: u64 = 5000;
/// The grass's width in the drawing's units: the bird's 24 and a tuft on
/// each side.
const GRASS_UNITS: f32 = 46.;
/// How much lower it sits at rest, the ground cutting it, in the drawing's
/// units.
const SUNK: f32 = 4.2;
/// What is left of it then is off its middle by this much.
const ASIDE: f32 = 2.4;

/// When the bird peeks: the one under way, or when the next is due, and
/// the timer that wakes the panel for it.
pub(super) struct Peek {
    started: Option<Instant>,
    next: Instant,
    wake: Option<Task<()>>,
}

impl Peek {
    pub(super) fn new() -> Self {
        Self {
            started: None,
            next: Instant::now() + FIRST,
            wake: None,
        }
    }
}

/// How the bird stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pose {
    /// 0 at rest in the grass, 1 up.
    up_ratio: f32,
    /// 1 to the right, -1 to the left; between them it is turning.
    facing_ratio: f32,
}

const REST: Pose = Pose {
    up_ratio: 0.,
    facing_ratio: 1.,
};

// literal: the peek's beats, as fractions of it (design/proposals/first-run-bird.html, B)
/// How the bird stands `at` into a peek.
fn peek(at: Duration) -> Pose {
    let f = at.as_secs_f32() / PEEK.as_secs_f32();
    let part =
        |from: f32, to: f32| crate::motion::ease_out(((f - from) / (to - from)).clamp(0., 1.));
    let turned = part(0.26, 0.32) - part(0.46, 0.52);
    Pose {
        up_ratio: part(0., 0.14) - part(0.66, 0.80),
        facing_ratio: 1. - 2. * turned,
    }
}

/// A pause between peeks, different each time (from the clock's
/// nanoseconds: no randomness needs to be any better here).
fn pause() -> Duration {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    PAUSE + Duration::from_millis(u64::from(nanos) % (PAUSE_MORE_MS + 1))
}

impl Panel {
    pub(super) fn first_run(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let bird = self.bird_now(window, cx);
        div()
            .border_t_1()
            .border_color(t.line)
            .pt(px(30.))
            .pb(px(32.))
            .px(px(44.))
            .flex()
            .flex_col()
            .items_center()
            .child(in_the_grass(bird, t.ink))
            .child(
                div()
                    .mt(px(14.))
                    .text_size(px(17.))
                    .line_height(px(24.))
                    .font_weight(FontWeight::BOLD)
                    .child("No tunnels yet"),
            )
            .child(
                div()
                    .mt(px(6.))
                    .text_center()
                    .line_height(px(21.))
                    .text_color(t.muted)
                    .child(
                        "Add the VPN your company gave you. Crake connects to it and sends through only what needs it.",
                    ),
            )
            .child(
                div()
                    .id("add-tunnel")
                    .mt(px(18.))
                    .px(px(28.))
                    .h(px(36.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .bg(t.accent)
                    .text_color(t.accent_ink)
                    .font_weight(FontWeight::BOLD)
                    .cursor_pointer()
                    .child("Add a tunnel\u{2026}")
                    .keys()
                    .on_click(cx.listener(|this, _, _, _| this.send(Request::NewTunnel(None))))
                    .test_support(),
            )
    }

    /// The bird now: mid-peek (asking for the next frame), or still, with a
    /// timer to wake the panel when the next peek is due.
    fn bird_now(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Pose {
        if !crate::motion::enabled(cx) {
            return REST;
        }
        let slow = crate::motion::slowed();
        let now = Instant::now();
        if let Some(started) = self.peek.started {
            let at = now.duration_since(started) / slow;
            if at < PEEK {
                window.request_animation_frame();
                return peek(at);
            }
            self.peek.started = None;
            self.peek.next = now + pause() * slow;
            self.peek.wake = None;
        }
        if now >= self.peek.next {
            self.peek.started = Some(now);
            window.request_animation_frame();
            return peek(Duration::ZERO);
        }
        if self.peek.wake.is_none() {
            let wait = self.peek.next - now;
            self.peek.wake = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                let _ = this.update(cx, |this, cx| {
                    this.peek.wake = None;
                    cx.notify();
                });
            }));
        }
        REST
    }
}

/// The bird between its tufts; the ground is the box's lower edge.
fn in_the_grass(pose: Pose, ink: gpui_kit::Rgba) -> impl IntoElement {
    let scale = BIRD / UNITS;
    let wide = GRASS_UNITS * scale;
    let sunk = 1. - pose.up_ratio;
    let place = point(px(ASIDE * sunk * scale), px(SUNK * sunk * scale));
    div()
        .relative()
        .w(px(wide))
        .h(px(BIRD))
        .overflow_hidden()
        .child(
            svg()
                .path("crake/bird-alone.svg")
                .absolute()
                .left(px((wide - BIRD) / 2.))
                .size(px(BIRD))
                .text_color(ink)
                .with_transformation(
                    Transformation::scale(size(pose.facing_ratio, 1.)).with_translation(place),
                ),
        )
        .child(
            svg()
                .path("crake/bird-grass.svg")
                .absolute()
                .w(px(wide))
                .h(px(BIRD))
                .text_color(ink),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bird_peeks_out_looks_both_ways_and_settles() {
        let at = |ms| peek(Duration::from_millis(ms));
        let up = |facing| Pose {
            up_ratio: 1.,
            facing_ratio: facing,
        };
        assert_eq!(at(0), REST);
        assert_eq!(at(600), up(1.));
        assert_eq!(at(1100), up(-1.), "up, looking left");
        assert_eq!(at(1600), up(1.));
        assert_eq!(at(2600), REST, "down again, where it started");
    }

    #[test]
    fn pauses_differ_within_reason() {
        let p = pause();
        assert!(p >= PAUSE && p <= PAUSE + Duration::from_millis(PAUSE_MORE_MS));
    }
}
