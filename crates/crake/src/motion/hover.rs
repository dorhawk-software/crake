//! Keep the control's hit area and focus binding while its colours ease.
use super::*;
use gpui_kit::{AnyElement, Element, Interactivity, Stateful, StyleRefinement, TestSupportExt};

type Button = Stateful<Div>;

#[derive(IntoElement)]
pub struct Hover<E: Element + Styled + StatefulInteractiveElement + ParentElement = Button> {
    control: E,
    fill: Option<Inks>,
    edge: Option<Inks>,
    ink: Option<Inks>,
    duration: Option<Duration>,
}

pub trait HoverExt {
    fn feedback(self) -> Hover;
}

impl HoverExt for Button {
    fn feedback(self) -> Hover {
        Hover {
            control: self,
            fill: None,
            edge: None,
            ink: None,
            duration: None,
        }
    }
}

impl Hover {
    /// Follow a reference's timed CSS ease, including its shortened return.
    pub fn timed(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    pub fn fill(mut self, off: Rgba, on: Rgba) -> Self {
        self.fill = Some(Inks { off, on });
        self
    }

    pub fn edge(mut self, off: Rgba, on: Rgba) -> Self {
        self.edge = Some(Inks { off, on });
        self
    }

    pub fn ink(mut self, off: Rgba, on: Rgba) -> Self {
        self.ink = Some(Inks { off, on });
        self
    }

    pub fn test_support(self) -> impl IntoElement {
        Hover {
            control: self.control.test_support(),
            fill: self.fill,
            edge: self.edge,
            ink: self.ink,
            duration: self.duration,
        }
    }
}

impl Styled for Hover {
    fn style(&mut self) -> &mut StyleRefinement {
        self.control.style()
    }
}
impl InteractiveElement for Hover {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.control.interactivity()
    }
}
impl StatefulInteractiveElement for Hover {}
impl ParentElement for Hover {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.control.extend(children);
    }
}

impl<E: Element + Styled + StatefulInteractiveElement + ParentElement> RenderOnce for Hover<E> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = Element::id(&self.control).expect("a stateful control has an id");
        if let Some(duration) = self.duration {
            let state = window.use_keyed_state(id, cx, |_, _| Tint::default());
            let motion = enabled(cx);
            let phase = state.read(cx).at(Instant::now(), motion);
            if state.read(cx).target() != phase {
                window.request_animation_frame();
            }
            let tone = |inks: Inks| gpui_kit::AnimationPhase(phase).interpolate(inks.off, inks.on);
            return self
                .control
                .on_hover(move |inside, _, cx| {
                    state.update(cx, |t, cx| {
                        t.change(*inside, Instant::now(), duration, enabled(cx));
                        cx.notify();
                    });
                })
                .when_some(self.fill, |c, pair| c.bg(tone(pair)))
                .when_some(self.edge, |c, pair| c.border_color(tone(pair)))
                .when_some(self.ink, |c, pair| c.text_color(tone(pair)))
                .into_any_element();
        }
        let over = window.use_keyed_state(id.clone(), cx, |_, _| false);
        let target = *over.read(cx);
        self.control
            .on_hover(move |inside, _, cx| {
                over.update(cx, |value, cx| {
                    *value = *inside;
                    cx.notify();
                });
            })
            .with_spring(id, toward(target), move |control, phase| {
                let tone = |inks: Inks| phase.interpolate(inks.off, inks.on);
                control
                    .when_some(self.fill, |c, pair| c.bg(tone(pair)))
                    .when_some(self.edge, |c, pair| c.border_color(tone(pair)))
                    .when_some(self.ink, |c, pair| c.text_color(tone(pair)))
            })
            .into_any_element()
    }
}

#[derive(Default)]
pub(crate) struct Tint {
    inside: bool,
    start_fraction: f32,
    since: Option<Instant>,
    lasts: Duration,
}

impl Tint {
    pub(crate) fn follow(
        &mut self,
        inside: bool,
        duration: Duration,
        window: &mut Window,
        cx: &App,
    ) -> f32 {
        let now = Instant::now();
        let moving = super::enabled(cx);
        if inside != self.inside || !moving {
            self.change(inside, now, duration, moving);
        }
        let value = self.at(now, moving);
        if value != self.target() {
            window.request_animation_frame();
        }
        value
    }
    fn target(&self) -> f32 {
        if self.inside { 1. } else { 0. }
    }

    fn at(&self, now: Instant, motion: bool) -> f32 {
        let Some(since) = self.since else {
            return self.target();
        };
        let elapsed = now.duration_since(since);
        if !motion || elapsed >= self.lasts {
            return self.target();
        }
        self.start_fraction
            + (self.target() - self.start_fraction)
                * css_ease(elapsed.as_secs_f32() / self.lasts.as_secs_f32())
    }

    fn change(&mut self, inside: bool, now: Instant, duration: Duration, motion: bool) {
        self.start_fraction = self.at(now, motion);
        self.inside = inside;
        self.since = motion.then_some(now);
        self.lasts = duration.mul_f32((self.target() - self.start_fraction).abs()) * slowed();
    }
}

/// CSS ease: cubic-bezier(.25,.1,.25,1).
fn css_ease(x: f32) -> f32 {
    const STEPS: usize = 14;
    const THREE: f32 = 3.;
    const X: f32 = 0.25;
    const Y: f32 = 0.1;
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..STEPS {
        let t = (lo + hi) / 2.;
        if THREE * X * (1. - t) * t + t * t * t < x {
            lo = t
        } else {
            hi = t
        }
    }
    let u = 1. - lo;
    THREE * u * lo * (u * Y + lo) + lo * lo * lo
}

#[cfg(test)]
mod tests {
    #[test]
    fn timed_hover_returns_from_the_current_tint() {
        use super::{Duration, Instant, Tint};
        let start = Instant::now();
        let duration = Duration::from_millis(160);
        let mut tint = Tint::default();
        tint.change(true, start, duration, true);
        let turn = start + duration / 2;
        let halfway = tint.at(turn, true);
        assert!((halfway - 0.8024).abs() < 0.001);
        tint.change(false, turn, duration, true);
        assert_eq!(tint.at(turn, true), halfway);
        assert!(tint.at(turn + duration / 4, true) < halfway);
        assert_eq!(tint.at(turn + Duration::from_millis(130), true), 0.);
        tint.change(true, turn + duration, duration, false);
        assert_eq!(tint.at(turn + duration, false), 1.);
    }
    use super::*;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{Context, TestAppContext, px, rgb};
    use std::{cell::Cell, rc::Rc};

    #[derive(IntoElement)]
    struct Sample(Rc<Cell<f32>>);

    impl RenderOnce for Sample {
        fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
            self.0.set(Rgba::from(window.text_style().color).r);
            div()
        }
    }

    struct Buttons(Rc<Cell<f32>>);

    impl Render for Buttons {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .child(
                    div()
                        .id("one")
                        .size(px(32.))
                        .feedback()
                        .ink(rgb(0), rgb(0xffffff))
                        .child(Sample(self.0.clone()))
                        .test_support(),
                )
                .child(div().id("two").size(px(32.)).test_support())
        }
    }

    #[gpui_kit::test]
    fn ink_follows_the_pointer_and_reverses_without_a_jump(cx: &mut TestAppContext) {
        let red = Rc::<Cell<f32>>::default();
        let window = cx.add_window(|_, _| Buttons(red.clone()));
        let point = |id: ElementId, cx: &mut TestAppContext| {
            cx.update_window(window.into(), |_, w, cx| {
                w.render_frame(cx);
                w.hover(id, cx);
            })
            .unwrap();
            cx.run_until_parked();
        };
        let frame = |millis, cx: &mut TestAppContext| {
            cx.executor().advance_clock(Duration::from_millis(millis));
            cx.update_window(window.into(), |_, w, cx| w.render_frame(cx))
                .unwrap();
            red.get()
        };
        point("two".into(), cx);
        frame(500, cx);
        point("one".into(), cx);
        frame(0, cx);
        let mid = frame(40, cx);
        assert!(
            mid > 0. && mid < 1.,
            "expected an intermediate ink, got {mid}"
        );
        point("two".into(), cx);
        assert_eq!(frame(0, cx), mid);
        assert_eq!(frame(500, cx), 0.);
        cx.update(|cx| cx.set_reduce_motion(true));
        point("one".into(), cx);
        assert_eq!(frame(0, cx), 1.);
    }
}
