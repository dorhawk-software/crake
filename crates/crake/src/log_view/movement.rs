//! One moving sheet underneath the fixed filter labels.
use super::*;
use std::time::{Duration, Instant};

const SLIDE: Duration = Duration::from_millis(220);
const FOLD: Duration = Duration::from_millis(240);
const REVEAL: Duration = Duration::from_millis(190);
const HOVER: Duration = Duration::from_millis(160);
const START: f32 = 0.32;

/// Solve x(t) for the approved cubic-bezier(.2,.8,.2,1), then read y(t).
pub(crate) fn curve(fraction: f32) -> f32 {
    const STEPS: usize = 16;
    const THREE: f32 = 3.;
    const X: f32 = 0.2;
    const Y: f32 = 0.8;
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..STEPS {
        let t = (lo + hi) / 2.;
        let x = THREE * X * t * (1. - t) + t * t * t;
        if x < fraction {
            lo = t;
        } else {
            hi = t;
        }
    }
    let t = (lo + hi) / 2.;
    THREE * t * (1. - t) * (Y * (1. - t) + t) + t * t * t
}

#[derive(Clone, Copy)]
pub(crate) struct Tween {
    from: Pixels,
    to: Pixels,
    since: Instant,
}

impl Tween {
    fn incoming(previous: Option<Self>, now: Instant) -> Self {
        let from = previous.map_or(px(START), |old| px(1.) - old.value(now, REVEAL));
        Self {
            from,
            to: px(1.),
            since: now,
        }
    }

    fn value(&self, now: Instant, duration: Duration) -> Pixels {
        let elapsed = now.duration_since(self.since);
        if elapsed >= duration || self.from == self.to {
            return self.to;
        }
        if elapsed.is_zero() {
            return self.from;
        }
        self.from + (self.to - self.from) * curve(elapsed.as_secs_f32() / duration.as_secs_f32())
    }

    fn aim(&mut self, to: Pixels, now: Instant, duration: Duration) {
        if self.to != to {
            self.from = self.value(now, duration);
            self.since = now;
            self.to = to;
        }
    }
}

#[derive(Default)]
pub(super) struct Motion {
    left: Option<Tween>,
    width: Option<Tween>,
    heights: std::collections::HashMap<rows::RowKey, Tween>,
    tints: std::collections::HashMap<rows::RowKey, crate::motion::Tint>,
    natural: std::rc::Rc<std::cell::Cell<Option<Pixels>>>,
    body: Option<Tween>,
    reveal: Option<Tween>,
    replacing: bool,
    current: rows::Outgoing,
    leaving: rows::Outgoing,
}

pub(crate) fn track(
    state: &mut Option<Tween>,
    to: Pixels,
    window: &mut Window,
    moving: bool,
) -> Pixels {
    travel(state, to, window, moving.then_some(SLIDE))
}

pub(crate) fn fold_phase(
    state: &mut Option<Tween>,
    open: bool,
    window: &mut Window,
    moving: bool,
) -> f32 {
    travel(state, px(f32::from(open)), window, moving.then_some(FOLD)).into()
}

pub(crate) fn travel(
    state: &mut Option<Tween>,
    to: Pixels,
    window: &mut Window,
    duration: Option<Duration>,
) -> Pixels {
    let Some(duration) = duration else {
        *state = None;
        return to;
    };
    let now = Instant::now();
    let tween = state.get_or_insert(Tween {
        from: to,
        to,
        since: now,
    });
    tween.aim(to, now, duration);
    let value = tween.value(now, duration);
    if value != to {
        window.request_animation_frame();
    }
    value
}

impl Motion {
    pub(super) fn tint(
        &mut self,
        key: &rows::RowKey,
        lit: bool,
        window: &mut Window,
        cx: &App,
    ) -> f32 {
        self.tints
            .entry(key.clone())
            .or_default()
            .follow(lit, HOVER, window, cx)
    }

    pub(super) fn replace(&mut self) {
        self.replacing = true;
    }

    pub(super) fn remember(&mut self, rows: &[Row], opened: Option<&rows::RowKey>, cx: &App) {
        if !crate::motion::enabled(cx) {
            self.current = Default::default();
            self.leaving = Default::default();
            return;
        }
        if self.replacing {
            self.leaving = std::mem::take(&mut self.current);
        }
        self.current.expanded = opened.map(|key| key.at);
        rows.clone_into(&mut self.current.entries);
    }

    /// Old decisions fade underneath; only the new buttons receive input.
    pub(super) fn results(&mut self, list: Div, window: &mut Window, cx: &App) -> impl IntoElement {
        let now = Instant::now();
        let moving = crate::motion::enabled(cx);
        let replace = std::mem::take(&mut self.replacing);
        if !moving {
            self.body = None;
            self.reveal = None;
        } else if replace && let Some(h) = self.natural.get() {
            let from = self.body.map_or(h, |old| old.value(now, FOLD));
            self.body = Some(Tween {
                from,
                to: from,
                since: now,
            });
            self.reveal = Some(Tween::incoming(self.reveal, now));
            window.request_animation_frame();
        } else if let Some(body) = &mut self.body {
            let h = self.natural.get().expect("a fold starts after measurement");
            body.aim(h, now, FOLD);
            if body.value(now, FOLD) == h {
                self.body = None;
            } else {
                window.request_animation_frame();
            }
        }
        let opacity = self.reveal.map_or(1., |v| f32::from(v.value(now, REVEAL)));
        if opacity < 1. {
            window.request_animation_frame();
        } else {
            self.reveal = None;
            self.leaving = Default::default();
        }
        let natural = self.natural.clone();
        div()
            .flex_none()
            .relative()
            .when_some(self.body, |d, v| {
                d.h(v.value(now, FOLD)).overflow_y_hidden()
            })
            .on_children_prepainted(move |children, _, _| {
                natural.set(Some(children.last().unwrap().size.height))
            })
            .when(!self.leaving.entries.is_empty(), |d| {
                d.child(
                    self.leaving
                        .paint(&Theme::current(cx))
                        .opacity(1. - opacity),
                )
            })
            .child(list.flex_none().opacity(opacity))
            .id("log-results")
            .test_support()
    }

    pub(super) fn sheet(&mut self, show: Show, window: &mut Window, cx: &App) -> Div {
        let moving = crate::motion::enabled(cx);
        let left = track(&mut self.left, left(show), window, moving);
        let width = track(&mut self.width, width(show), window, moving);
        div()
            .absolute()
            .top(px(4.))
            .left(left)
            .w(width)
            .h(px(32.))
            .rounded(px(6.))
            .bg(Theme::current(cx).panel)
            .shadow_sm()
    }

    pub(super) fn height(
        &mut self,
        key: &rows::RowKey,
        to: Pixels,
        window: &mut Window,
        cx: &App,
    ) -> Pixels {
        let now = Instant::now();
        let tween = self.heights.entry(key.clone()).or_insert(Tween {
            from: to,
            to,
            since: now,
        });
        tween.aim(to, now, FOLD);
        if !crate::motion::enabled(cx) {
            tween.from = to;
        }
        let value = tween.value(now, FOLD);
        if value != to {
            window.request_animation_frame();
        }
        value
    }
}

pub(super) fn width(show: Show) -> Pixels {
    match show {
        Show::Everything => px(83.3),
        Show::Routed => px(82.2),
        Show::LeftAlone => px(100.3),
        Show::Undone => px(85.8),
        Show::Tunnels => px(86.7),
    }
}
fn left(show: Show) -> Pixels {
    Show::ALL
        .into_iter()
        .take_while(|s| *s != show)
        .fold(px(4.), |x, s| x + width(s) + px(4.))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reversing_a_filter_preserves_both_visible_opacities() {
        let since = Instant::now();
        let forward = Tween::incoming(None, since);
        let turn = since + REVEAL / 3;
        let reverse = Tween::incoming(Some(forward), turn);
        assert_eq!(
            reverse.value(turn, REVEAL),
            px(1.) - forward.value(turn, REVEAL)
        );
        assert_eq!(reverse.value(turn + REVEAL, REVEAL), px(1.));
    }
    #[test]
    fn a_reversal_starts_at_the_visible_position() {
        let since = Instant::now();
        let mut tween = Tween {
            from: px(0.),
            to: px(100.),
            since,
        };
        let now = since + SLIDE / 2;
        let visible = tween.value(now, SLIDE);
        assert!(visible > px(90.) && visible < px(100.));
        tween.aim(px(0.), now, SLIDE);
        assert_eq!(tween.value(now, SLIDE), visible);
        assert_eq!(tween.value(now + SLIDE, SLIDE), px(0.));
    }
}
