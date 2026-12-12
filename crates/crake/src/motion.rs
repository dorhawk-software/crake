//! Motion (design/proposals/animations.html): every animation marks something
//! that happened; short, eased, no bounce. Off when GNOME's animations are
//! off (or CRAKE_MOTION=off): everything then appears at once.

use std::sync::LazyLock;

use gpui_kit::prelude::*;
use gpui_kit::{
    AnimationExt as _, Div, ElementId, Rgba, SpringAnimation, SpringAnimationElement, SpringConfig,
    div,
};

/// CRAKE_MOTION=slow: this many times slower. ease_out's curve: cubic.
const SLOW: u32 = 10;
const CUBIC: i32 = 3;

static ENABLED: LazyLock<bool> = LazyLock::new(|| {
    if std::env::var("CRAKE_MOTION").as_deref() == Ok("off") {
        return false;
    }
    std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "enable-animations"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() != "false")
        .unwrap_or(true)
});

pub fn enabled() -> bool {
    *ENABLED
}

/// CRAKE_MOTION=slow (development): everything ten times slower, to look at.
pub fn slowed() -> u32 {
    if std::env::var("CRAKE_MOTION").as_deref() == Ok("slow") {
        SLOW
    } else {
        1
    }
}

/// cubic-bezier(.2, 0, 0, 1)-like: quick start, gentle landing.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t).powi(CUBIC)
}

/// Critically damped (damping = 2 * sqrt(stiffness)): no overshoot, there
/// in about 150 ms.
const STIFFNESS: f32 = 1600.;
const DAMPING: f32 = 80.;

/// The one spring what changes in place moves on, the switch's: from where
/// it is now, so a change of mind turns it round halfway. First drawn, it
/// is already there. With animations off, it lands at once (main.rs tells
/// GPUI).
pub fn toward(on: bool) -> SpringAnimation<bool> {
    let slow = slowed() as f32;
    SpringAnimation::new(SpringConfig::new(
        STIFFNESS / (slow * slow),
        DAMPING / slow,
        1.,
    ))
    .to(on)
}

/// The two inks words change between.
#[derive(Clone, Copy)]
pub struct Inks {
    pub off: Rgba,
    pub on: Rgba,
}

/// Words whose ink changes with a state: it eases from one to the other.
pub fn inked(
    id: impl Into<ElementId>,
    on: bool,
    inks: Inks,
    words: Div,
) -> SpringAnimationElement<Div> {
    words.with_spring(id, toward(on), move |words, phase| {
        words.text_color(phase.interpolate(inks.off, inks.on))
    })
}

/// What comes and goes while its window is open: it fades in, and stays
/// drawn until it has faded out. There from the start, it doesn't fade.
pub fn comes(
    id: impl Into<ElementId>,
    shown: bool,
    what: impl IntoElement,
) -> SpringAnimationElement<Div> {
    let what = what.into_any_element();
    div().with_spring(id, toward(shown), move |place, phase| {
        // Asked for, it takes its place at once, before it can be seen.
        if shown || phase.0 > 0. {
            place.opacity(phase.0).child(what)
        } else {
            place
        }
    })
}

/// What takes another's place: it fades in as it's first drawn. Give each
/// thing in that place an id of its own.
pub fn arrives(id: impl Into<ElementId>, what: impl IntoElement) -> SpringAnimationElement<Div> {
    div()
        .child(what)
        .with_spring(id, toward(true).from(false), |place, phase| {
            place.opacity(phase.0)
        })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::Duration;

    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{Context, Entity, TestAppContext, TestSupportExt as _, Window, px};

    use super::*;

    /// A frame at 60 Hz, and more of them than a change takes.
    const FRAME: Duration = Duration::from_millis(16);
    const UNTIL_LANDED: usize = 60;

    /// A window with something that comes and goes, and how far the last
    /// frame drew a change of tone.
    struct Place {
        shown: bool,
        drawn: Rc<Cell<f32>>,
    }

    impl Render for Place {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let drawn = self.drawn.clone();
            div()
                .size_full()
                .child(comes(
                    "place",
                    self.shown,
                    div().id("what").size(px(10.)).test_support(),
                ))
                .child(
                    div().with_spring("tone", toward(self.shown), move |tone, phase| {
                        drawn.set(phase.0);
                        tone
                    }),
                )
        }
    }

    struct Opened {
        window: gpui_kit::AnyWindowHandle,
        place: Entity<Place>,
        drawn: Rc<Cell<f32>>,
    }

    impl Opened {
        fn new(cx: &mut TestAppContext) -> Self {
            let drawn = Rc::<Cell<f32>>::default();
            let window = cx.add_window({
                let drawn = drawn.clone();
                |_, _| Place {
                    shown: false,
                    drawn,
                }
            });
            let place = window.root(cx).unwrap();
            cx.run_until_parked();
            Self {
                window: window.into(),
                place,
                drawn,
            }
        }

        fn set(&self, shown: bool, cx: &mut TestAppContext) {
            self.place.update(cx, |place, cx| {
                place.shown = shown;
                cx.notify();
            });
            cx.run_until_parked();
        }

        fn frame(&self, cx: &mut TestAppContext) {
            cx.executor().advance_clock(FRAME);
            cx.update_window(self.window, |_, window, cx| window.simulate_next_frame(cx))
                .unwrap();
            cx.run_until_parked();
        }

        fn there(&self, cx: &mut TestAppContext) -> bool {
            cx.update_window(self.window, |_, window, _| {
                window.try_find(ElementId::Name("what".into())).is_some()
            })
            .unwrap()
        }

        fn phase(&self) -> f32 {
            self.drawn.get()
        }
    }

    /// What goes stays drawn until it has faded out, then is gone.
    #[gpui_kit::test]
    fn what_goes_is_drawn_until_it_has_faded(cx: &mut TestAppContext) {
        let opened = Opened::new(cx);
        assert!(!opened.there(cx), "not asked for yet, and drawn");
        opened.set(true, cx);
        assert!(opened.there(cx), "asked for, and not in its place at once");
        for _ in 0..UNTIL_LANDED {
            opened.frame(cx);
        }
        opened.set(false, cx);
        opened.frame(cx);
        assert!(opened.there(cx), "gone in one frame");
        for _ in 0..UNTIL_LANDED {
            opened.frame(cx);
        }
        assert!(!opened.there(cx), "still drawn once it had faded");
    }

    /// A change of mind halfway turns round from where the change is.
    #[gpui_kit::test]
    fn a_change_turns_round_from_where_it_is(cx: &mut TestAppContext) {
        let opened = Opened::new(cx);
        opened.set(true, cx);
        for _ in 0..4 {
            opened.frame(cx);
        }
        let halfway = opened.phase();
        assert!(halfway > 0. && halfway < 1., "at {halfway} after 4 frames");
        opened.set(false, cx);
        assert!(
            (opened.phase() - halfway).abs() < 0.2,
            "jumped from {halfway} to {}",
            opened.phase()
        );
        for _ in 0..UNTIL_LANDED {
            opened.frame(cx);
        }
        assert!(opened.phase() == 0., "landed at {}", opened.phase());
    }

    /// With the system's motion reduced, a change lands at once.
    #[gpui_kit::test]
    fn reduced_motion_lands_at_once(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_reduce_motion(true));
        let opened = Opened::new(cx);
        opened.set(true, cx);
        assert!(opened.there(cx) && opened.phase() == 1.);
        opened.set(false, cx);
        assert!(!opened.there(cx) && opened.phase() == 0.);
    }
}
