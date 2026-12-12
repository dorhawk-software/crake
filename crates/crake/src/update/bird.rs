//! The bird before a version's notice (design/proposals/update-notification.html):
//! still, dashed with its dashes going round while it downloads (the
//! connecting head's motion, `head`), or with trouble's red badge,
//! ringed in the notice's colour.

use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::{Path, PathBuilder, Pixels, Point, div, point, px, svg};

use crate::theme::Theme;

use super::step::Bird;
use crate::head::{Dashes, Round, Scale, Units};

/// The notice's bird, in px.
const SIZE: f32 = 22.;
// literal: the proposal's dashed bird (its viewBox, stroke and dashes)
const VIEW: f32 = 32.;
// literal: the proposal's dashed bird (its viewBox, stroke and dashes)
const STROKE: f32 = 2.4;
// literal: the proposal's dashed bird; its outline is about 113 units
const BIRD: Dashes = Dashes {
    dash: Units(4.),
    gap: Units(3.),
    outline: Units(120.),
};

pub fn bird(bird: Bird, since: Instant, t: &Theme) -> impl IntoElement + use<> {
    let layer = |path: &'static str, color| {
        svg()
            .absolute()
            .top_0()
            .left_0()
            .size(px(SIZE))
            .path(path)
            .text_color(color)
    };
    let head = div().relative().flex_none().size(px(SIZE));
    match bird {
        Bird::Still => head.child(layer("crake/bird.svg", t.ink)),
        // The badge ringed in the notice's own colour, as the proposal
        // draws it (a 1.6 stroke over a 5.5 circle).
        Bird::Trouble => head
            .child(layer("crake/bird.svg", t.ink))
            .child(layer("crake/notice-ring.svg", t.surface))
            .child(layer("crake/notice-trouble.svg", t.danger))
            .child(layer("crake/notice-mark.svg", t.on_danger)),
        Bird::Working => head.child(working(t.ink, since)),
    }
}

/// The bird outlined in dashes going round, every frame until it's gone.
fn working(color: gpui_kit::Rgba, since: Instant) -> impl IntoElement {
    gpui_kit::canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            if let Some(p) = path(bounds.origin, crate::head::phase(since, cx)) {
                window.paint_path(p, color);
            }
            window.request_animation_frame();
        },
    )
    .size(px(SIZE))
    .flex_none()
}

// literal: the proposal's dashed bird (its outline)
fn path(origin: Point<Pixels>, round: Round) -> Option<Path<Pixels>> {
    let s = SIZE / VIEW;
    let at = |x: f32, y: f32| point(origin.x + px(x * s), origin.y + px(y * s));
    let mut p = PathBuilder::stroke(px(STROKE * s)).dash_array(&BIRD.along(round, Scale(s)));
    p.move_to(at(6.42, 20.39));
    p.line_to(at(4.11, 16.98));
    p.cubic_bezier_to(at(8.81, 3.56), at(1.55, 9.93), at(3.64, 5.44));
    p.line_to(at(13.04, 2.02));
    p.cubic_bezier_to(at(18.03, 4.04), at(14.92, 1.34), at(17.03, 2.17));
    p.line_to(at(26.27, 4.76));
    p.line_to(at(20.42, 10.62));
    p.line_to(at(19.75, 12.56));
    p.line_to(at(19.92, 16.55));
    p.line_to(at(19.50, 22.50));
    p.cubic_bezier_to(at(29.00, 32.00), at(19.50, 26.50), at(26.00, 28.50));
    p.line_to(at(2.00, 32.00));
    p.line_to(at(4.50, 22.00));
    p.close();
    p.build().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bird_is_drawn_and_its_dashes_cover_it() {
        assert!(path(point(px(0.), px(0.)), Round(0.4)).is_some());
        let total: f32 = BIRD
            .along(Round(0.4), Scale(1.))
            .into_iter()
            .map(f32::from)
            .sum();
        assert!(total >= 113., "{total}");
    }
}
