//! Small controls shared by the windows.

use std::time::{Duration, Instant};

use gpui_kit::component::scroll::{Scrollbar, ScrollbarThumbStyle};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt as _, App, DispatchPhase, Div, ElementId, Entity, FontWeight,
    MouseExitEvent, MouseMoveEvent, Pixels, ScrollHandle, SharedString, SpringAnimationElement,
    Stateful, Svg, TestSupportExt as _, Window, div, px,
};

use crate::motion::HoverExt as _;
use crate::motion::toward;
use crate::theme::{Theme, fonts};

/// One segment of a segmented control (`count` of them, `chosen` filled
/// teal). Each segment draws its own edges and the chosen one is framed in
/// its own colour: a grey rim around dark teal reads as blur in light mode.
pub fn segment(
    id: impl Into<ElementId>,
    i: usize,
    count: usize,
    chosen: Option<usize>,
    height: Pixels,
    t: &Theme,
) -> Stateful<Div> {
    let selected = chosen == Some(i);
    let last = i + 1 == count;
    // The line between two segments belongs to the chosen one: it draws both
    // its sides, the one after it no left edge.
    let after_chosen = i > 0 && chosen == Some(i - 1);
    div()
        .id(id)
        .h(height)
        .flex()
        .items_center()
        .justify_center()
        .border_t_1()
        .border_b_1()
        .when(!after_chosen, |b| b.border_l_1())
        .when(last || selected, |b| b.border_r_1())
        .border_color(if selected { t.accent } else { t.line_strong })
        .when(i == 0, |b| b.rounded_l(px(6.)))
        .when(last, |b| b.rounded_r(px(6.)))
        .bg(if selected { t.accent } else { t.panel })
        .text_color(if selected { t.accent_ink } else { t.ink })
        .cursor_pointer()
}

/// A small action or link (DESIGN.md, "Small actions and links";
/// design/proposals/text-actions.html, A): ink, 13 px, semibold, with an ink
/// underline, the hand when pointed at. Never teal: the only teal you click
/// is the one primary action.
pub fn action(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    t: &Theme,
) -> Stateful<Div> {
    action_look(id, t.ink).child(label.into())
}

/// `action`, for words that change (`words_turn`).
pub fn action_look(id: impl Into<ElementId>, ink: gpui_kit::Rgba) -> Stateful<Div> {
    div()
        .id(id)
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
        .underline()
        .cursor_pointer()
}

/// What a control says, off and on.
pub struct Words {
    pub off: SharedString,
    pub on: SharedString,
}

/// One takes the other's place: it fades out, then the other in.
pub fn words_turn(on: bool, words: Words) -> SpringAnimationElement<Div> {
    /// Where one gives way to the other.
    const HALFWAY: f32 = 0.5;
    div().with_spring("words", toward(on), move |place, phase| {
        let says = if phase.0 < HALFWAY {
            &words.off
        } else {
            &words.on
        };
        let away = (phase.0 - HALFWAY).abs() / HALFWAY;
        place.opacity(away).child(says.clone())
    })
}

/// A question asked where it was raised (DESIGN.md, "Asked in place"): a
/// tinted block a little wider than the rows, over the row that asked.
pub fn asked(t: &Theme) -> Div {
    div()
        .mx(px(-16.))
        .my(px(10.))
        .py(px(14.))
        .px(px(16.))
        .rounded(px(8.))
        .bg(t.surface)
}

/// A quiet box (Edit, Remove…, Clear log…): words only. `armed`: the colour
/// it takes when pointed at (a destructive action is quiet until then;
/// design/proposals/audit-2026-10-17.html, 2).
pub fn small_button(
    id: impl Into<gpui_kit::ElementId>,
    label: &'static str,
    ink: gpui_kit::Rgba,
    armed: Option<gpui_kit::Rgba>,
    t: &Theme,
) -> crate::motion::Hover {
    div()
        .id(id)
        .feedback()
        .when_some(armed, |b, c| b.edge(t.line, c).ink(ink, c))
        .h(px(34.))
        .px(px(12.))
        .flex()
        .items_center()
        .border_1()
        .border_color(t.line)
        .rounded(px(6.))
        .bg(t.panel)
        .text_color(ink)
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .cursor_pointer()
        .on_mouse_down(gpui_kit::MouseButton::Left, |_, _, cx| {
            cx.stop_propagation()
        })
        .child(label)
}

/// A notice's answer: a quiet box, its line the notice's.
pub fn notice_box(
    id: impl Into<gpui_kit::ElementId>,
    label: impl IntoElement,
    line: gpui_kit::Rgba,
    t: &Theme,
) -> crate::motion::Hover {
    div()
        .id(id)
        .h(px(30.))
        .px(px(12.))
        .flex()
        .flex_none()
        .items_center()
        .border_1()
        .border_color(line)
        .rounded(px(6.))
        .bg(t.panel)
        .text_color(t.ink)
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .feedback()
        .edge(line, t.muted)
        .cursor_pointer()
        .child(label)
}

/// CRAKE_OPEN=<menu> (development): that menu is open from the start.
pub fn opened() -> Option<&'static str> {
    std::env::var("CRAKE_OPEN").ok().map(|menu| &*menu.leak())
}

/// A bar of tabs. Its line lies under them: as the bar's border it would be
/// painted over the open tab's underline, and half of that would show.
pub fn tab_bar(line: gpui_kit::Rgba) -> Div {
    div().relative().flex().child(
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(px(1.))
            .bg(line),
    )
}

/// A tab in its bar: its words in ink and a line of its own under them, so
/// it reads as something to press; the line grows stronger when pointed at
/// and is teal under the open one
/// (design/proposals/what-can-be-clicked.html, 1, A).
pub fn tab(id: impl Into<ElementId>, selected: bool, t: &Theme) -> crate::motion::Hover {
    let (rest, pointed_at) = if selected {
        (t.accent, t.accent)
    } else {
        (t.line_strong, t.muted)
    };
    div()
        .id(id)
        .feedback()
        .edge(rest, pointed_at)
        .flex()
        .border_b_2()
        .border_color(rest)
        .text_color(t.ink)
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
}

/// A notice's command in its own box, on one line: it scrolls rather than
/// breaks. On `paper`, its edge `line`; its Copy is a `notice_box` beside it.
pub fn command_box(
    id: impl Into<gpui_kit::ElementId>,
    command: impl Into<gpui_kit::SharedString>,
    line: gpui_kit::Rgba,
    paper: gpui_kit::Rgba,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .min_w_0()
        .h(px(30.))
        .px(px(10.))
        .flex()
        .items_center()
        .bg(paper)
        .border_1()
        .border_color(line)
        .rounded(px(6.))
        .font_family(fonts::MONO)
        .text_size(px(13.))
        .whitespace_nowrap()
        .overflow_x_scroll()
        .child(command.into())
}

/// Around a way out's words, so it is easy to press.
pub const NOT_NOW_PAD: gpui_kit::Pixels = px(8.);

/// A notice's way out: muted words without a box.
pub fn not_now(id: impl Into<gpui_kit::ElementId>, t: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(30.))
        .px(NOT_NOW_PAD)
        .flex()
        .flex_none()
        .items_center()
        .text_color(t.muted)
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .cursor_pointer()
        .child("Not now")
}

/// "Copied", after what was copied: an acknowledgement, so muted, with the
/// app's check (DESIGN.md: never teal).
pub fn copied(t: &Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .ml(px(8.))
        .text_size(px(12.))
        .text_color(t.muted)
        .child(
            gpui_kit::svg()
                .path("crake/check.svg")
                .size(px(12.))
                .text_color(t.muted),
        )
        .child("Copied")
}

/// A Copy button's word: "Copied" takes its place for a moment, muted. One
/// fades out, then the other in.
pub fn copy_word(copied: bool, t: &Theme) -> SpringAnimationElement<Div> {
    /// Where one word gives way to the other.
    const HALFWAY: f32 = 0.5;
    let (ink, muted) = (t.ink, t.muted);
    div().with_spring("copy-word", toward(copied), move |place, phase| {
        let word = if phase.0 < HALFWAY { "Copy" } else { "Copied" };
        let away = (phase.0 - HALFWAY).abs() / HALFWAY;
        place
            .text_color(phase.interpolate(ink, muted))
            .opacity(away)
            .child(word)
    })
}

/// "Copy for helpdesk", and "Copied" in its place for a moment: the one
/// fades out, then the other in. The button keeps the longer word's width.
pub fn helpdesk_word(copied: bool) -> SpringAnimationElement<Div> {
    /// Each word takes half of the change.
    const HALVES: f32 = 2.;
    div()
        .relative()
        .with_spring("helpdesk-word", toward(copied), |place, phase| {
            let (before, after) = (1. - phase.0 * HALVES, phase.0 * HALVES - 1.);
            let place = place.child(div().opacity(before).child("Copy for helpdesk"));
            if after <= 0. {
                return place;
            }
            let word = div()
                .absolute()
                .inset_0()
                .flex()
                .justify_center()
                .opacity(after);
            place.child(word.child("Copied"))
        })
}

/// A checkbox's box, `frame` (its size, corners and border): ticked, it
/// fills teal and its `tick` fades in.
pub fn tick_box(on: bool, frame: Div, tick: Svg, t: &Theme) -> SpringAnimationElement<Div> {
    let (edge, fill) = (t.line_strong, t.accent);
    frame.with_spring("box", toward(on), move |frame, phase| {
        let filled = phase.0;
        frame
            .border_color(phase.interpolate(edge, fill))
            .bg(gpui_kit::Rgba {
                a: fill.a * filled,
                ..fill
            })
            .child(div().opacity(filled).child(tick))
    })
}

/// A scrolling area's scroll, kept with the window under `id`: the area
/// tracks it (`track_scroll`), and `over` lays its scrollbar over it.
pub fn scroll_handle(id: &'static str, window: &mut Window, cx: &mut App) -> ScrollHandle {
    window
        .use_keyed_state(
            ElementId::Name(format!("{id}-scroll").into()),
            cx,
            |_, _| ScrollHandle::new(),
        )
        .read(cx)
        .clone()
}

/// How a scrollbar comes and goes (DESIGN.md, Scrollbars): in as the
/// pointer enters what scrolls, held a moment after it leaves, then out.
const BAR_IN: Duration = Duration::from_millis(150);
const BAR_HOLD: Duration = Duration::from_millis(300);
const BAR_OUT: Duration = Duration::from_millis(300);

/// A thumb in a margin, and once it's pointed at or held.
const THUMB: Pixels = px(4.);
const THUMB_HELD: Pixels = px(6.);

/// What an area's scrollbar moves, and where it stands.
pub struct Bar<'a> {
    scroll: &'a ScrollHandle,
    margin: Option<Pixels>,
}

impl<'a> From<&'a ScrollHandle> for Bar<'a> {
    fn from(scroll: &'a ScrollHandle) -> Self {
        Self {
            scroll,
            margin: None,
        }
    }
}

impl<'a> Bar<'a> {
    /// In the middle of the margin the area has past its rows: as far from
    /// them as from the edge, and all of the margin takes hold of it
    /// (DESIGN.md, Scrollbars).
    pub fn in_margin(scroll: &'a ScrollHandle, margin: Pixels) -> Self {
        Self {
            scroll,
            margin: Some(margin),
        }
    }

    fn drawn(self) -> Scrollbar {
        let bar = Scrollbar::vertical(self.scroll);
        let Some(margin) = self.margin else {
            return bar;
        };
        let centred = move |thumb: ScrollbarThumbStyle, width: Pixels| {
            thumb
                .width(width)
                .inset((margin - width) / 2.)
                .radius(width / 2.)
        };
        bar.styles(|styles| {
            styles
                .track(|track| track.width(margin))
                .thumb(|thumb| centred(thumb, THUMB))
                .thumb_hover(|thumb| centred(thumb, THUMB_HELD))
                .thumb_active(|thumb| centred(thumb, THUMB_HELD))
        })
    }
}

/// Whether the pointer is over a scrolling area, since when, and how many
/// times it came or went (each turn starts its fade afresh).
#[derive(Clone, Copy, Default)]
struct Pointed {
    over: bool,
    at: Option<Instant>,
    turn: u32,
}

/// What scrolls, with its scrollbar over it while the pointer is over it.
/// `area` keeps its own size and scrolls with `scroll`; the container
/// around it holds still, follows the pointer, and carries the bar (inside
/// the area it would scroll away). gpui-kit's own "hover" means pointing at
/// the bar's thin strip, not at what scrolls (the user saw it stay on
/// after leaving the window over it, 2026-10-21): the bar is drawn always
/// (`Theme::sync_components`), and shown here.
pub fn over<'a>(
    id: &'static str,
    area: impl IntoElement,
    bar: impl Into<Bar<'a>>,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let state = window.use_keyed_state(
        ElementId::Name(format!("{id}-pointed").into()),
        cx,
        |_, _| Pointed::default(),
    );
    let pointed = *state.read(cx);
    let turn = ElementId::Name(format!("{id}-bar-{}", pointed.turn).into());
    let bar = div()
        .absolute()
        .inset_0()
        // Where tests see the bar shown.
        .child(
            div()
                .id(ElementId::Name(format!("{id}-bar").into()))
                .absolute()
                .inset_0()
                .test_support(),
        )
        .child(bar.into().drawn());
    let fading = pointed
        .at
        .is_some_and(|at| at.elapsed() < BAR_HOLD + BAR_OUT);
    let layer = if pointed.over {
        Some(
            bar.with_animation(turn, Animation::new(BAR_IN), |el, t| el.opacity(t))
                .into_any_element(),
        )
    } else if fading {
        let held = BAR_HOLD.as_secs_f32() / (BAR_HOLD + BAR_OUT).as_secs_f32();
        Some(
            bar.with_animation(turn, Animation::new(BAR_HOLD + BAR_OUT), move |el, t| {
                el.opacity(1. - ((t - held) / (1. - held)).max(0.))
            })
            .into_any_element(),
        )
    } else {
        None
    };
    div()
        .id(ElementId::Name(format!("{id}-over").into()))
        .relative()
        .flex()
        .flex_col()
        .min_h_0()
        .child(area)
        .children(layer)
        // Where the pointer is, against the area's bounds, on every move,
        // and out when it leaves the window: not hover, which the bar's own
        // layer blocks once shown (it flickered in and out, 2026-10-21).
        .child(
            gpui_kit::canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let moved = state.clone();
                    window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                        if phase == DispatchPhase::Bubble {
                            pointed_at(&moved, bounds.contains(&e.position), window, cx);
                        }
                    });
                    let left = state.clone();
                    window.on_mouse_event(move |_: &MouseExitEvent, phase, window, cx| {
                        if phase == DispatchPhase::Bubble {
                            pointed_at(&left, false, window, cx);
                        }
                    });
                },
            )
            .absolute()
            .inset_0(),
        )
}

/// The pointer came over the area (or left it): the bar comes (or holds,
/// fades and goes).
fn pointed_at(state: &Entity<Pointed>, over: bool, window: &mut Window, cx: &mut App) {
    if state.read(cx).over == over {
        return;
    }
    state.update(cx, |p, _| {
        p.over = over;
        p.at = Some(Instant::now());
        p.turn = p.turn.wrapping_add(1);
    });
    window.refresh();
    if !over {
        // Once it has faded, it goes.
        window
            .spawn(cx, async move |cx| {
                cx.background_executor().timer(BAR_HOLD + BAR_OUT).await;
                let _ = cx.update(|window, _| window.refresh());
            })
            .detach();
    }
}

/// A list already pointed at (an open drop-down): its scrollbar shows
/// while it's open and longer than it is tall.
pub fn over_shown(area: impl IntoElement, scroll: &ScrollHandle) -> Div {
    div()
        .relative()
        .flex()
        .flex_col()
        .min_h_0()
        .child(area)
        .child(Bar::from(scroll).drawn())
}
