//! Motion (design/proposals/animations.html): every animation marks something
//! that happened; short, eased, no bounce. Off when the system asks for less
//! motion (or CRAKE_MOTION=off): everything then appears at once.

use std::time::{Duration, Instant};

mod hover;
pub(crate) use hover::Tint;
pub use hover::{Hover, HoverExt};

use gpui_kit::prelude::*;
use gpui_kit::{
    AnimationExt as _, App, Div, ElementId, Pixels, Rgba, SpringAnimation, SpringAnimationElement,
    SpringConfig, Window, div,
};

/// CRAKE_MOTION=slow: this many times slower. ease_out's curve: cubic.
const SLOW: u32 = 10;
const CUBIC: i32 = 3;

/// Whether things move: not with the system asking for less motion, which
/// GPUI's toolkit reads (macOS's Reduce motion, Windows' Animation effects,
/// the desktop's setting on Linux) and `heed_system` completes.
pub fn enabled(cx: &App) -> bool {
    !cx.reduce_motion()
}

/// What the toolkit's own reading at the start (`gpui_kit::init`) leaves
/// out. A change later is read as the panel opens (`windows::open_panel`).
pub fn heed_system(cx: &mut App) {
    if std::env::var("CRAKE_MOTION").as_deref() == Ok("off") || gnome_animations_off() {
        cx.set_reduce_motion(true);
    }
}

/// GNOME's animations switched off, asked of GNOME itself: before its
/// portal says so (Ubuntu's LTS releases), the toolkit doesn't know.
fn gnome_animations_off() -> bool {
    cfg!(target_os = "linux")
        && std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "enable-animations"])
            .output()
            .is_ok_and(|said| said.stdout.trim_ascii() == b"false")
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

/// A motion that runs once: from `since` (it may be yet to come), this long.
#[derive(Clone, Copy)]
pub struct Run {
    since: Instant,
    lasts: Duration,
}

impl Run {
    pub fn new(since: Instant, lasts: Duration) -> Self {
        Self { since, lasts }
    }

    /// How far along it is, 0 to 1, eased. Asks for the next frame until
    /// it has landed.
    pub fn eased(self, window: &mut Window, cx: &App) -> f32 {
        if !enabled(cx) {
            return 1.;
        }
        let t = self.since.elapsed().div_duration_f32(self.lasts * slowed());
        if t < 1. {
            window.request_animation_frame();
        }
        ease_out(t)
    }
}

/// Critically damped (damping = 2 * sqrt(stiffness)): no overshoot, there
/// in about 150 ms.
const STIFFNESS: f32 = 1600.;
const DAMPING: f32 = 80.;

/// The one spring what changes in place moves on, the switch's: from where
/// it is now, so a change of mind turns it round halfway. First drawn, it
/// is already there. With animations off, it lands at once.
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

/// What a place shows, and whether something else was there before it.
struct Turn {
    shows: ElementId,
    turned: bool,
}

/// Whether something else was in this place before `shows`, since the
/// window opened. (The place is where this is called from.)
#[track_caller]
fn turned(shows: &ElementId, window: &mut Window, cx: &mut App) -> bool {
    let turn = window.use_state(cx, |_, _| Turn {
        shows: shows.clone(),
        turned: false,
    });
    turn.update(cx, |turn, _| {
        turn.turned |= turn.shows != *shows;
        turn.shows = shows.clone();
        turn.turned
    })
}

/// What a place shows now, named `shows`: a step, a question. What takes
/// another's place fades in; what the window opened with is just there.
#[track_caller]
pub fn turns(
    shows: impl Into<ElementId>,
    what: impl IntoElement,
    window: &mut Window,
    cx: &mut App,
) -> SpringAnimationElement<Div> {
    let shows = shows.into();
    let here = if turned(&shows, window, cx) {
        toward(true).from(false)
    } else {
        toward(true)
    };
    div()
        .child(what)
        .with_spring(shows, here, |place, phase| place.opacity(phase.0))
}

pub enum Closed {
    Down,
    Right,
}

/// A disclosure turns a single sign in place.
pub fn chevron(open: bool, closed: Closed, ink: Rgba) -> impl IntoElement {
    use gpui_kit::{Transformation, px, radians, svg};
    use std::f32::consts::{FRAC_PI_2, PI};
    let (path, size, angle) = match closed {
        Closed::Down => ("crake/chevron-down.svg", px(12.), PI),
        Closed::Right => ("crake/chevron-right.svg", px(14.), FRAC_PI_2),
    };
    svg().path(path).size(size).text_color(ink).with_spring(
        "chevron",
        toward(open),
        move |sign, phase| {
            sign.with_transformation(Transformation::rotate(radians(angle * phase.0)))
        },
    )
}

/// Measure the unconstrained content under the clip. This also accommodates
/// wrapped gateway names and a changing number of addresses.
#[derive(IntoElement)]
pub struct Disclosure {
    pub id: ElementId,
    pub open: bool,
    pub body: Div,
    /// Set by who opens it, cleared once it has landed: until then what
    /// scrolls keeps up with it.
    pub opening: Option<std::rc::Rc<std::cell::Cell<bool>>>,
}

impl RenderOnce for Disclosure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let height = window.use_keyed_state(self.id.clone(), cx, |_, _| {
            std::cell::Cell::new(Pixels::ZERO)
        });
        let full = height.read(cx).get();
        let frame = div()
            .overflow_hidden()
            .on_children_prepainted(move |children, _, cx| {
                if let Some(first) = children.first() {
                    height.read(cx).set(first.size.height);
                }
            });
        frame.with_spring(self.id, toward(self.open), move |frame, phase| {
            if let (1., Some(opening)) = (phase.0, &self.opening) {
                opening.set(false);
            }
            if !self.open && phase.0 == 0. {
                return frame;
            }
            let frame = frame.child(self.body.flex_none()).opacity(phase.0);
            if phase.0 == 1. {
                frame
            } else {
                frame.h(full * phase.0)
            }
        })
    }
}

/// A row that has gone from its list, still drawn: it fades as its `height`
/// folds, so what's under it moves up instead of jumping.
pub fn folds(
    id: impl Into<ElementId>,
    height: Pixels,
    row: impl IntoElement,
) -> SpringAnimationElement<Div> {
    div().overflow_hidden().child(row).with_spring(
        id,
        toward(false).from(true),
        move |place, phase| place.h(height * phase.0).opacity(phase.0),
    )
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{Context, Entity, TestAppContext, TestSupportExt as _, px};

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

    /// What the system asked for stands. Until 2026-12-12 the app put GNOME's
    /// answer over it: on a Mac and on Windows, where there's no GNOME to
    /// ask, Crake moved whatever the system said.
    #[gpui_kit::test]
    fn the_systems_wish_for_less_motion_stands(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_reduce_motion(true);
            heed_system(cx);
            assert!(!enabled(cx));
        });
    }

    /// A place that shows one thing, then another.
    struct Steps {
        step: usize,
        fades: Rc<Cell<bool>>,
    }

    impl Render for Steps {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.fades
                .set(turned(&("step", self.step).into(), window, cx));
            div()
        }
    }

    /// The step a window opens with is just there; one that takes another's
    /// place fades in, the first one too when it's back.
    #[gpui_kit::test]
    fn what_takes_anothers_place_fades_in(cx: &mut TestAppContext) {
        let fades = Rc::<Cell<bool>>::default();
        let shown = fades.clone();
        let window = cx.add_window(|_, _| Steps {
            step: 1,
            fades: shown,
        });
        let steps = window.root(cx).unwrap();
        cx.run_until_parked();
        assert!(!fades.get(), "what the window opened with faded in");
        for step in [2, 1] {
            steps.update(cx, |steps, cx| {
                steps.step = step;
                cx.notify();
            });
            cx.run_until_parked();
            assert!(fades.get(), "step {step} jumped in");
        }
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
