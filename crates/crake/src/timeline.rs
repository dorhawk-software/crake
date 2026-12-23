//! The timeline both charts are: the panel's “Last hour” and tunnel detail's
//! “Today through X”, each at its own span and size. Grey bars are traffic;
//! teal two-stroke ticks are where Crake routed a host, decisions close
//! together sharing one with how many above it; hollow circles are hosts it
//! tried and left alone. Pointing at it reads it
//! (design/proposals/chart-hover.html, tunnel-detail-chart.html): a dotted
//! hairline at the moment, and in place of the time row one line about it,
//! in the log's words.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, PathBuilder, Window, canvas, div, point, px, relative};

use crate::chart::{CLEARANCE, CONTOUR, On, Pointed, Pointing};
use crate::model::Mark;
use crate::theme::{Theme, fonts};

/// Where the pointer is (minutes ago), and the chart's left edge and width
/// on screen as last painted: kept by the view that shows the chart.
#[derive(Default, Clone)]
pub struct Hover {
    /// Persistent selection in tunnel detail, independent of the pointer.
    pub selected: Option<jiff::Timestamp>,
    pub at: Option<f32>,
    pub decision: Option<crate::model::Decision>,
    pub geometry: Rc<Cell<(f32, f32)>>,
}

impl Hover {
    /// The hour includes the legend and clock. The day only tracks the plot.
    pub fn track<V: 'static>(
        target: gpui_kit::Stateful<Div>,
        span: std::time::Duration,
        cx: &mut Context<V>,
        get: fn(&mut V) -> &mut Hover,
    ) -> gpui_kit::Stateful<Div> {
        let minutes = span.as_secs_f32() / crate::units::SECS_PER_MINUTE_F;
        target
            .on_mouse_move(
                cx.listener(move |this, e: &gpui_kit::MouseMoveEvent, _, cx| {
                    let hover = get(this);
                    let (left, width) = hover.geometry.get();
                    if width <= 2. * INSET {
                        return;
                    }
                    let x = f32::from(e.position.x) - left;
                    let plot = width - 2. * INSET;
                    let ago = (minutes * (1. - (x - INSET) / plot)).clamp(0., minutes);
                    if hover.at != Some(ago) {
                        hover.at = Some(ago);
                        cx.notify();
                    }
                }),
            )
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if !*hovered {
                    get(this).at = None;
                    cx.notify();
                }
            }))
    }
}

/// A chart's drawing, in px from its top.
#[derive(Clone, Copy)]
pub struct Shape {
    pub hour: bool,
    /// Where the baseline is; the chart is a pixel taller.
    pub baseline: f32,
    /// A bar's width, and its height with the least and the most traffic.
    pub bar: f32,
    pub bar_min: f32,
    pub bar_max: f32,
    /// The two strokes of a tick: their width and heights.
    pub tick: f32,
    pub tick_heights: [f32; 2],
    /// The count above a merged tick: its top.
    pub count_top: f32,
}

/// A3.1's shallow hour. Merged ticks reserve room for their count.
pub const LAST_HOUR: Shape = Shape {
    hour: true,
    baseline: 45.,
    bar: 3.6,
    bar_min: 3.,
    bar_max: 26.,
    tick: 3.2,
    tick_heights: [40., 30.],
    count_top: 0.,
};

/// E1, with room above the ticks for a count.
pub const TODAY: Shape = Shape {
    hour: false,
    baseline: 87.,
    bar: 7.,
    bar_min: 2.,
    bar_max: 79.,
    tick: 3.,
    tick_heights: [65., 49.],
    count_top: 0.,
};

/// What one chart shows.
pub struct Timeline {
    /// Minutes shown, the right edge being now.
    pub span: f32,
    /// Traffic: (minutes ago of the bar's middle, bytes), a bar per `bin`
    /// minutes.
    pub bars: Vec<(f32, u64)>,
    pub bin: f32,
    pub marks: Vec<Mark>,
    /// How far each mark's two strokes have grown in (1 when not arriving).
    pub grown: Vec<[f32; 2]>,
    /// A bar's line: "6.7 MB went direct", "18 MB through ACME".
    pub words: Box<dyn Fn(u64) -> String>,
    /// A moment without traffic.
    pub nothing: String,
    /// The time row: (where, 0 to 1; its text). The ends align to the
    /// chart's edges, the rest centre on their moment.
    pub axis: Vec<(f32, String)>,
    pub shape: Shape,
}

/// "13:21", local time, `ago` minutes ago.
pub fn clock(ago: f32) -> String {
    jiff::Zoned::now()
        .checked_sub(jiff::SignedDuration::from_secs(
            (ago * crate::units::SECS_PER_MINUTE_F) as i64,
        ))
        .map(|z| z.strftime("%H:%M").to_string())
        .unwrap_or_default()
}

use crate::chart::INSET;

/// What the pointer readout and the painting agree on: a "left alone" ring
/// (its centre above the baseline, its radius), and how far short of what
/// it points at the hairline stops.
const RING_R: f32 = 4.5;
const HOUR_LIFT: f32 = 12.;
const DAY_LIFT: f32 = 10.;

impl Shape {
    fn ring_lift(self) -> f32 {
        if self.hour { HOUR_LIFT } else { DAY_LIFT }
    }

    fn readout(self, t: &Theme) -> Div {
        let line = div().min_w_0().truncate().line_height(px(18.));
        if self.hour {
            line.text_size(px(12.)).text_color(t.muted)
        } else {
            line.text_size(px(13.)).text_color(t.ink)
        }
    }
}
const HAIRLINE_GAP: f32 = 3.;
/// Between a tick's two strokes.
const STROKE_GAP: f32 = 1.8;
/// The pointer is on a mark within this many pixels of it (on a chart at
/// least MIN_POINT_WIDTH wide).
const NEAR_PX: f32 = 6.;
const MIN_POINT_WIDTH: f32 = 100.;

/// A moment's place on a chart `width` wide that shows `total` minutes.
#[derive(Clone, Copy)]
struct Plot {
    width: f32,
    total: f32,
}

impl Plot {
    /// `m` minutes ago, from the chart's left.
    fn x(self, m: f32) -> f32 {
        INSET + (self.width - 2. * INSET) * (self.total - m) / self.total
    }
}

impl Timeline {
    fn bar_height(&self, bytes: u64, max: f32) -> f32 {
        let s = self.shape;
        (s.bar_max * bytes as f32 / max).max(s.bar_min)
    }

    fn plot(&self, width: f32) -> Plot {
        Plot {
            width: width.max(MIN_POINT_WIDTH),
            total: self.span,
        }
    }

    /// How far right of its first stroke a tick's middle is.
    fn tick_dx(&self) -> f32 {
        (self.shape.tick + self.stroke_gap()) / 2.
    }

    fn stroke_gap(&self) -> f32 {
        const DAY_GAP: f32 = 4.;
        if self.shape.hour { STROKE_GAP } else { DAY_GAP }
    }

    pub(crate) fn fraction(&self, mark: &Mark, width: f32) -> f32 {
        self.mark_x(mark, self.plot(width)) / width
    }

    /// A mark's middle: between a tick's strokes, a ring's centre.
    fn mark_x(&self, m: &Mark, plot: Plot) -> f32 {
        plot.x(m.ago)
            + if self.shape.hour && m.routed {
                self.tick_dx()
            } else {
                0.
            }
    }

    /// What the pointer at `m` minutes ago is on: a mark close by, else
    /// that moment's bar.
    fn pointed(&self, m: f32, plot: Plot, decision: Option<jiff::Timestamp>) -> Pointed {
        let x = plot.x(m);
        let off = |mark: &Mark| (self.mark_x(mark, plot) - x).abs();
        let near = self
            .marks
            .iter()
            .enumerate()
            .filter(|(_, mark)| {
                decision.map_or_else(|| off(mark) <= NEAR_PX, |at| mark.entries.contains(&at))
            })
            .min_by(|(_, a), (_, b)| off(a).total_cmp(&off(b)));
        match near {
            Some((i, mark)) => Pointed {
                time_text: mark.time.clone(),
                text: mark.text.clone(),
                place: Pointing {
                    x: self.mark_x(mark, plot),
                    top: self.top_of(mark, plot),
                    on: On::Mark(i),
                },
            },
            None => self.pointed_bar(m, plot),
        }
    }

    fn inspection(&self, hover: &Hover) -> Option<Pointed> {
        let (_, width) = hover.geometry.get();
        let at = hover.at?;
        let decision = hover.decision.as_ref();
        let mut pointed = self.pointed(
            at,
            self.plot(width),
            decision.and_then(crate::model::Decision::at),
        );
        if let Some(row) = decision {
            pointed.time_text.clone_from(&row.time);
            pointed.text.clone_from(&row.entry.message);
        }
        Some(pointed)
    }

    pub fn inspected_mark(&self, hover: &Hover) -> Option<&Mark> {
        match self.inspection(hover)?.place.on {
            On::Mark(i) => self.marks.get(i),
            _ => None,
        }
    }

    /// What the hairline stops above: a mark's count or the line around it,
    /// or the tick a ring stands under.
    fn top_of(&self, mark: &Mark, plot: Plot) -> f32 {
        let s = self.shape;
        let [tall, _] = s.tick_heights;
        let tick = |m: &Mark| match m.count {
            0 | 1 => s.baseline - tall - CLEARANCE,
            _ => s.count_top,
        };
        if mark.routed {
            return tick(mark).min(s.baseline - tall - CLEARANCE - CONTOUR);
        }
        let ring = s.baseline - s.ring_lift() - RING_R - crate::chart::LINE / 2.;
        let x = plot.x(mark.ago);
        self.marks
            .iter()
            .filter(|m| m.routed && (self.mark_x(m, plot) - x).abs() <= self.tick_dx() + s.tick)
            .map(tick)
            .fold(ring - CLEARANCE - CONTOUR, f32::min)
    }

    fn pointed_bar(&self, m: f32, plot: Plot) -> Pointed {
        let max = self.bars.iter().map(|b| b.1).max().unwrap_or(0).max(1) as f32;
        let bar = self
            .bars
            .iter()
            .enumerate()
            .filter(|(_, (ago, bytes))| (ago - m).abs() <= self.bin / 2. && *bytes > 0)
            .min_by(|(_, a), (_, b)| (a.0 - m).abs().total_cmp(&(b.0 - m).abs()));
        match bar {
            Some((i, (ago, bytes))) => Pointed {
                time_text: clock(*ago),
                text: (self.words)(*bytes),
                place: Pointing {
                    x: plot.x(*ago),
                    top: self.shape.baseline - self.bar_height(*bytes, max),
                    on: On::Bar(i),
                },
            },
            None => Pointed {
                time_text: clock(m),
                text: self.nothing.clone(),
                place: Pointing {
                    x: plot.x(m),
                    top: self.shape.baseline + HAIRLINE_GAP,
                    on: On::Nothing,
                },
            },
        }
    }

    /// The chart and its row underneath. `hover` is the showing view's
    /// (`get` finds it there), which the pointer moves.
    pub fn element<V: 'static>(
        self,
        hover: &Hover,
        t: &Theme,
        cx: &mut Context<V>,
        get: fn(&mut V) -> &mut Hover,
    ) -> Div {
        let shape = self.shape;
        let span = std::time::Duration::from_secs_f32(self.span * crate::units::SECS_PER_MINUTE_F);
        let pointed = self.inspection(hover);
        let mono = |s: String| {
            div()
                .font_family(fonts::MONO)
                .text_size(px(11.))
                .line_height(px(14.))
                .when(shape.hour, |d| d.line_height(px(18.)))
                .when(!shape.hour, |d| d.text_size(px(13.)).line_height(px(20.)))
                .text_color(t.muted)
                .whitespace_nowrap()
                .child(s)
        };
        let under = match &pointed {
            Some(Pointed {
                time_text, text, ..
            }) => div()
                .flex()
                .items_baseline()
                .gap(px(8.))
                .min_w_0()
                // One line's height for both: on one baseline.
                .child(mono(time_text.clone()).line_height(px(18.)))
                .child(shape.readout(t).child(text.clone())),
            None => {
                let mut row = div().relative().w_full().h_full();
                for (at, text) in &self.axis {
                    row = row.child(if *at <= 0. {
                        div().absolute().left_0().child(mono(text.clone()))
                    } else if *at >= 1. {
                        div().absolute().right_0().child(mono(text.clone()))
                    } else {
                        // Centred under its moment.
                        div()
                            .absolute()
                            .left(relative(*at))
                            .w(px(40.))
                            .ml(px(-20.))
                            .flex()
                            .justify_center()
                            .child(mono(text.clone()))
                    });
                }
                row
            }
        };
        let counts = self.counts(t);
        let paint = Paint {
            selected_index: hover
                .selected
                .and_then(|ts| self.marks.iter().position(|m| m.entries.contains(&ts))),
            pointing: pointed.map(|p| p.place),
            max: self.bars.iter().map(|b| b.1).max().unwrap_or(0).max(1) as f32,
            accent: t.accent,
            ink: t.ink,
            muted: t.muted,
            panel: t.panel,
            base: t.line_strong,
            grey: t.bars,
            timeline: self,
        };
        let geometry = hover.geometry.clone();
        div()
            .child(
                div()
                    .id("chart")
                    .relative()
                    .w_full()
                    .h(px(shape.baseline + 1.))
                    // practices-allow pop: each chart has a fixed layout throughout its lifetime
                    .when(!shape.hour, |plot| plot.mt(px(8.)).cursor_crosshair())
                    .when(!shape.hour, |plot| Hover::track(plot, span, cx, get))
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                geometry
                                    .set((f32::from(bounds.left()), f32::from(bounds.size.width)));
                            },
                            move |bounds, _, window, _| paint.paint(bounds, window),
                        )
                        .size_full(),
                    )
                    .child(counts),
            )
            .child(
                div()
                    .h(px(18.))
                    // practices-allow pop: each chart has a fixed axis height
                    .when(!shape.hour, |d| d.h(px(20.)))
                    .mt(px(4.))
                    .flex()
                    .items_baseline()
                    .child(under),
            )
    }

    /// Above ticks that stand for several decisions: how many, in accent,
    /// centred over the tick's two strokes.
    fn counts(&self, t: &Theme) -> Div {
        let mut counts = div().absolute().top_0().left_0().size_full();
        for m in self.marks.iter().filter(|m| m.routed && m.count > 1) {
            counts = counts.child(
                div()
                    .absolute()
                    .top(px(self.shape.count_top))
                    .left(relative((self.span - m.ago) / self.span))
                    .w(px(20.))
                    .ml(px(-10. + 2. + self.shape.tick * 0.8))
                    .flex()
                    .justify_center()
                    .font_family(fonts::MONO)
                    .text_size(px(11.))
                    .line_height(px(12.))
                    // Undone (all of them): grey, as its tick.
                    // practices-allow pop: it turns with its tick, which the canvas paints
                    .text_color(if m.undone { t.muted } else { t.accent })
                    .child(m.count.to_string()),
            );
        }
        counts
    }
}

/// What the canvas draws: the timeline and the pointer's moment.
struct Paint {
    selected_index: Option<usize>,
    timeline: Timeline,
    max: f32,
    pointing: Option<Pointing>,
    accent: gpui_kit::Rgba,
    ink: gpui_kit::Rgba,
    muted: gpui_kit::Rgba,
    panel: gpui_kit::Rgba,
    base: gpui_kit::Rgba,
    grey: gpui_kit::Rgba,
}

impl Paint {
    fn pointed_bar(&self, index: usize) -> bool {
        self.pointing.is_some_and(|p| match p.on {
            On::Mark(i) if self.timeline.shape.hour => {
                self.timeline.marks[i].ago.round() == self.timeline.bars[index].0
            }
            _ => p.on == On::Bar(index),
        })
    }

    // literal: the chart's drawing (DESIGN.md, Charts)
    fn paint(&self, bounds: gpui_kit::Bounds<gpui_kit::Pixels>, window: &mut Window) {
        let tl = &self.timeline;
        let s = tl.shape;
        let w = f32::from(bounds.size.width);
        let (left, top) = (f32::from(bounds.left()), f32::from(bounds.top()));
        let baseline = top + s.baseline;
        let x_of = |ago: f32| left + INSET + (w - 2. * INSET) * (tl.span - ago) / tl.span;
        for (i, (ago, bytes)) in tl.bars.iter().enumerate() {
            if *bytes == 0 {
                continue;
            }
            let h = tl.bar_height(*bytes, self.max);
            if let Some(p) =
                crate::chart::bar(x_of(*ago), s.bar, baseline, h, window.scale_factor())
            {
                let on = self.pointed_bar(i);
                window.paint_path(p, if on { self.muted } else { self.grey });
            }
        }
        // The hairline never draws over a bar, a tick or a circle: it ends
        // 3 px above whatever stands at that moment.
        if let Some(p) = self.pointing {
            let x = left + p.x;
            let end = top + p.top - HAIRLINE_GAP;
            if end - (top + 2.) >= 4. {
                let mut line = PathBuilder::stroke(px(1.)).dash_array(&[px(2.), px(3.)]);
                line.move_to(point(px(x), px(top + 2.)));
                line.line_to(point(px(x), px(end)));
                if let Ok(p) = line.build() {
                    window.paint_path(p, self.base);
                }
            }
        }
        // A stroke grown `g` of the way up from the baseline.
        let stroke_top =
            |height: f32, g: f32| (baseline - height * g).min(baseline - crate::chart::LINE);
        let [tall, short] = s.tick_heights;
        let strokes = |x: f32| {
            let first = if s.hour { x } else { x - tl.tick_dx() };
            [(first, tall), (first + s.tick + tl.stroke_gap(), short)]
        };
        let grown = |i: usize| tl.grown.get(i).copied().unwrap_or([1., 1.]);
        let on = |i: usize| {
            self.selected_index == Some(i) || self.pointing.is_some_and(|p| p.on_mark(i))
        };
        // What's pointed at wears a line around it, under every other mark.
        for (i, m) in tl.marks.iter().enumerate().filter(|(i, _)| on(*i)) {
            let x = x_of(m.ago);
            if !m.routed {
                let tones = crate::chart::Tones {
                    line: self.base,
                    panel: self.panel,
                };
                if s.hour {
                    continue;
                }
                crate::chart::around_ring(
                    point(x, baseline - s.ring_lift()),
                    RING_R,
                    tones,
                    window,
                );
                continue;
            }
            let edge = CLEARANCE + CONTOUR;
            for ((x, height), g) in strokes(x).into_iter().zip(grown(i)) {
                let top = stroke_top(height, g) - edge;
                let around = crate::chart::rounded_bar(x, top, baseline, s.tick + 2. * edge);
                if let Some(p) = around.filter(|_| g > 0.) {
                    window.paint_path(p, self.base);
                }
            }
        }
        // A tick keeps clear of the bars: a gap in the panel's colour
        // around it, drawn before the baseline so the baseline stays whole
        // (DESIGN.md, Charts).
        for (i, m) in tl.marks.iter().enumerate().filter(|(_, m)| m.routed) {
            for ((x, height), g) in strokes(x_of(m.ago)).into_iter().zip(grown(i)) {
                if g <= 0. {
                    continue;
                }
                let gap = crate::chart::rounded_bar(
                    x,
                    stroke_top(height, g) - CLEARANCE,
                    baseline,
                    s.tick + 3.,
                );
                if let Some(p) = gap {
                    window.paint_path(p, self.panel);
                }
            }
        }
        let mut line = PathBuilder::stroke(px(1.));
        line.move_to(point(px(left), px(baseline + 0.5)));
        line.line_to(point(px(left + w), px(baseline + 0.5)));
        if let Ok(p) = line.build() {
            window.paint_path(p, self.base);
        }
        // The one pointed at last: a ring is whole over its neighbours.
        let (pointed, rest): (Vec<_>, Vec<_>) =
            tl.marks.iter().enumerate().partition(|(i, _)| on(*i));
        for (i, m) in rest.into_iter().chain(pointed) {
            let x = x_of(m.ago);
            if m.routed {
                for ((x, height), g) in strokes(x).into_iter().zip(grown(i)) {
                    if g <= 0. {
                        continue;
                    }
                    if let Some(p) =
                        crate::chart::rounded_bar(x, stroke_top(height, g), baseline, s.tick)
                    {
                        // Undone: grey (teal means Crake decided, and that
                        // decision was taken back).
                        window.paint_path(p, if m.undone { self.muted } else { self.accent });
                    }
                }
            } else {
                let radius = if s.hour { RING_R + 2. } else { RING_R };
                if let Some(p) = crate::chart::circle(x, baseline - s.ring_lift(), radius, None) {
                    window.paint_path(p, self.panel);
                }
                let ring = Some(crate::chart::LINE);
                if let Some(p) = crate::chart::circle(x, baseline - s.ring_lift(), RING_R, ring) {
                    window.paint_path(p, if on(i) { self.ink } else { self.muted });
                }
            }
        }
    }
}
