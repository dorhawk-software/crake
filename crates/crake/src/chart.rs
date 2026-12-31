//! Drawing shared by the charts.

use gpui_kit::{PathBuilder, Pixels, point, px};

/// Crex crex, in logical pixels. Plotted events keep the chart's tall
/// stroke; its companion always has the same 8:11 height ratio.
pub const CREX_WIDTH: f32 = 3.;
pub const CREX_GAP: f32 = 2.;
pub const CREX_TALL: f32 = 11.;
pub const CREX_SHORT: f32 = 8.;
pub const CREX_OFFSET: f32 = (CREX_WIDTH + CREX_GAP) / 2.;

pub struct CrexHeight(pub f32);

impl CrexHeight {
    pub const fn strokes(self) -> [f32; 2] {
        [self.0, self.0 * CREX_SHORT / CREX_TALL]
    }
}

/// The plot's margin inside a chart, each side: the first and last bars stay
/// clear of the edge. Painting and pointing both go by it.
pub const INSET: f32 = 2.;
/// The charts' line: a ring's outline, the lowest a tick stroke sits.
pub const LINE: f32 = 1.6;
/// The clear space around a mark, and the line around the one pointed at
/// past it (design/proposals/pointing-and-grouping.html, A).
pub const CLEARANCE: f32 = 1.5;
pub const CONTOUR: f32 = 2.;

/// What the pointer reads: its time and one line about it, where its
/// hairline stands and stops (from the chart's left and top), and what
/// shows that it's pointed at.
pub struct Pointed {
    pub time_text: String,
    pub text: String,
    pub place: Pointing,
}

#[derive(Clone, Copy)]
pub struct Pointing {
    pub x: f32,
    pub top: f32,
    pub on: On,
}

impl Pointing {
    /// It's on the mark that is `i`th of the chart's.
    pub fn on_mark(&self, i: usize) -> bool {
        self.on == On::Mark(i)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum On {
    /// A mark, by its place among them: it wears a line around it.
    Mark(usize),
    /// A bar, by its place among them: it's darker.
    Bar(usize),
    Nothing,
}

/// The two tones of a line around something: the line's, and the panel's
/// inside it.
#[derive(Clone, Copy)]
pub struct Tones {
    pub line: gpui_kit::Rgba,
    pub panel: gpui_kit::Rgba,
}

/// The line around a ring, the ring itself drawn over it.
pub fn around_ring(
    center: gpui_kit::Point<f32>,
    radius: f32,
    tones: Tones,
    window: &mut gpui_kit::Window,
) {
    let inner = radius + LINE / 2. + CLEARANCE;
    for (r, color) in [(inner + CONTOUR, tones.line), (inner, tones.panel)] {
        if let Some(p) = circle(center.x, center.y, r, None) {
            window.paint_path(p, color);
        }
    }
}

/// A traffic bar centred on `x`, `width` wide, standing on `base`, `height`
/// tall. Its edges snap to whole device pixels and every bar gets the same
/// pixel width: at fractional positions anti-aliasing would draw some bars
/// a pixel thinner than their neighbours.
pub fn bar(
    x: f32,
    width: f32,
    base: f32,
    height: f32,
    scale: f32,
) -> Option<gpui_kit::Path<Pixels>> {
    let scale = scale.max(1.);
    let w = (width * scale).round().max(1.);
    let left = ((x - width / 2.) * scale).round() / scale;
    let right = left + w / scale;
    let top = ((base - height) * scale).round() / scale;
    let base = (base * scale).round() / scale;
    let mut p = PathBuilder::fill();
    p.move_to(point(px(left), px(base)));
    p.line_to(point(px(left), px(top)));
    p.line_to(point(px(right), px(top)));
    p.line_to(point(px(right), px(base)));
    p.close();
    p.build().ok()
}

/// A chart bar with a flat bottom on the baseline and a rounded top: a
/// stroke of the two-stroke tick (DESIGN.md, Charts).
pub fn rounded_bar(x: f32, top: f32, base: f32, w: f32) -> Option<gpui_kit::Path<Pixels>> {
    let r = w / 2.;
    let mut p = PathBuilder::fill();
    p.move_to(point(px(x - r), px(base)));
    p.line_to(point(px(x - r), px(top + r)));
    p.arc_to(
        point(px(r), px(r)),
        px(0.),
        false,
        true,
        point(px(x + r), px(top + r)),
    );
    p.line_to(point(px(x + r), px(base)));
    p.close();
    p.build().ok()
}

/// A circle, filled or (with a width) stroked.
pub fn circle(cx: f32, cy: f32, r: f32, stroke: Option<f32>) -> Option<gpui_kit::Path<Pixels>> {
    let mut p = match stroke {
        Some(w) => PathBuilder::stroke(px(w)),
        None => PathBuilder::fill(),
    };
    let radii = point(px(r), px(r));
    p.move_to(point(px(cx - r), px(cy)));
    p.arc_to(radii, px(0.), false, true, point(px(cx + r), px(cy)));
    p.arc_to(radii, px(0.), false, true, point(px(cx - r), px(cy)));
    p.close();
    p.build().ok()
}

#[cfg(test)]
mod tests {
    /// The routed mark's path with its top left corner at `corner`.
    fn routed_mark(corner: gpui_kit::Point<f32>) -> String {
        let gpui_kit::Point { x, y } = corner;
        let (second, foot, tall, short) = (x + 5., y + 11., y + 1.5, y + 4.5);
        let top = "a1.5 1.5 0 0 1 3 0";
        format!("M{x} {foot}V{tall}{top}V{foot}ZM{second} {foot}V{short}{top}V{foot}Z")
    }

    #[test]
    fn crex_icons_have_two_equal_round_tops_and_one_flat_baseline() {
        let pair = routed_mark(gpui_kit::point(0., 0.));
        for svg in [
            include_str!("../../../assets/icons/mark-routed.svg"),
            include_str!("../../../assets/icons/line-routed.svg"),
            include_str!("../../../assets/icons/tray-routed.svg"),
            include_str!("../../../assets/icons/log-sent.svg"),
            include_str!("../../../assets/icons/log-tick.svg"),
            include_str!("../../../assets/icons/section-learning.svg"),
        ] {
            assert!(svg.contains(&pair), "incorrect routed mark: {svg}");
        }
        let about = include_str!("settings_view/art/path.svg");
        assert!(
            about.contains(&routed_mark(gpui_kit::point(134., 64.))),
            "About: {about}"
        );
    }

    #[test]
    fn crex_timeline_strokes_keep_the_height_ratio() {
        assert_eq!(super::CREX_OFFSET * 2. - super::CREX_WIDTH, 2.);
        for shape in [crate::timeline::LAST_HOUR, crate::timeline::TODAY] {
            assert_eq!(shape.tick, 3.);
            let [a, b] = shape.tick_heights;
            assert!((b - a * 8. / 11.).abs() < 0.0001);
        }
    }
}
