//! The day's line beside a log row: whole, dotted where a tunnel was lost,
//! or fading under the day's last row.

use super::*;
use crate::model::outage::Dotted;

/// The time's column, the line's left edge in the gutter beside it, and
/// its weight.
pub(super) const TIME: f32 = 52.;
const LINE_X: f32 = 12.;
const LINE: f32 = 1.5;
/// Gradient angle from top to bottom.
const DOWN: f32 = 180.;
/// Where a row's mark is on the line.
const MARK_AT: f32 = 22.;
/// The dotted stretch: a dot's size, the way to the next, and how clear of
/// a row's own dot it stays.
const DOT: f32 = 1.8;
const DOTS_APART: f32 = 4.5;
const CLEAR: f32 = 4.5;

/// The line of a row: over its mark and under it.
pub(super) fn line(dotted: Dotted, (first, last): (bool, bool), t: &Theme) -> Div {
    let over = if first && !dotted.above {
        fading(t.line_strong, true)
    } else {
        part(dotted.above, t)
    };
    let under = match (dotted.below, last) {
        (false, true) => fading(t.line_strong, false).bottom_0(),
        (dotted, _) => part(dotted, t).bottom_0(),
    };
    // The stretch stays clear of the dots it hangs between.
    let ends = |dotted, own_dot| if dotted && own_dot { CLEAR } else { 0. };
    let over_ends = MARK_AT - ends(dotted.above, !dotted.below);
    let under_starts = MARK_AT + ends(dotted.below, !dotted.above);
    div()
        .absolute()
        .left(px(TIME + LINE_X))
        .top_0()
        .bottom_0()
        .w(px(LINE))
        .child(over.top_0().h(px(over_ends)))
        .child(under.top(px(under_starts)))
}

fn part(dotted: bool, t: &Theme) -> Div {
    let part = div().absolute().left_0().w(px(LINE));
    if !dotted {
        return part.bg(t.line_strong);
    }
    part.child(dots(t.muted))
}

fn fading(ink: gpui_kit::Rgba, rising: bool) -> Div {
    // To the line's own colour, clear: to clear black it ended in a dark
    // tail on a dark panel (2026-11-30).
    let clear = gpui_kit::Rgba { a: 0., ..ink };
    div()
        .absolute()
        .left_0()
        .w(px(LINE))
        .bg(gpui_kit::linear_gradient(
            if rising { 0. } else { DOWN },
            gpui_kit::linear_color_stop(ink, 0.),
            gpui_kit::linear_color_stop(clear, 1.),
        ))
}

/// Dots down the whole height, evenly, so one row's run on into the next's.
fn dots(ink: gpui_kit::Rgba) -> impl IntoElement {
    let paint = move |bounds: gpui_kit::Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
        let height = f32::from(bounds.size.height);
        let count = (height / DOTS_APART).round();
        let step = height / count;
        for i in 0..count as usize {
            let middle = i as f32 * step + step / 2.;
            let at = gpui_kit::point(
                bounds.origin.x + px((LINE - DOT) / 2.),
                bounds.origin.y + px(middle - DOT / 2.),
            );
            let dot = gpui_kit::Bounds::new(at, gpui_kit::size(px(DOT), px(DOT)));
            window.paint_quad(gpui_kit::fill(dot, ink).corner_radii(px(DOT / 2.)));
        }
    };
    gpui_kit::canvas(|_, _, _| (), paint).size_full()
}
