//! The log's day chart: traffic and decisions through the day, zoomable.

use super::*;
use gpui_kit::AnimationExt as _;

use crate::chart::{CLEARANCE, CONTOUR, On, Pointed, Pointing};
use crate::units::{HOURS_PER_DAY, MINUTES_PER_HOUR, minutes_today as now_minutes};

/// Within half a minute of now (or of the whole day) counts as "now".
const NOW_SLACK: f32 = 0.5;
/// The chart's width until it's been measured.
pub(super) const MIN_WIDTH: f32 = 900.;
/// Round times to label the axis with, in minutes: 6 h down to 1 min.
const WIDE: f32 = 180.;
const FINE: f32 = 5.;
pub(super) const INSET: f32 = 10.;
/// A wheel step narrows or widens the shown span by this much.
const ZOOM_IN: f32 = 0.8;
const ZOOM_OUT: f32 = 1.25;
/// Bar sizes to choose from, in minutes, finest first; bars stay at least
/// BAR_SPACING pixels apart.
const BIN_SIZES: [f32; 6] = [1., 2., 5., 10., 15., 30.];
const BAR_SPACING: f32 = 6.;
/// The pointer is on a mark within this many pixels of its middle.
const NEAR_PX: f32 = 8.;
/// A merged tick's count: its top.
const COUNT_TOP: f32 = 6.;

// literal: the chart's drawing (DESIGN.md, Charts; design/screens/log.html)
/// A tick's stroke: right of its moment, its tip from the chart's top.
struct Stroke {
    dx: f32,
    top: f32,
}
const HEIGHTS: [f32; 2] = crate::chart::CrexHeight(BASELINE - 23.).strokes();
const TICK: [Stroke; 2] = [
    Stroke {
        dx: -TICK_DX,
        top: BASELINE - HEIGHTS[0],
    },
    Stroke {
        dx: TICK_DX,
        top: BASELINE - HEIGHTS[1],
    },
];
/// How far right of its moment a tick's middle is.
const TICK_DX: f32 = crate::chart::CREX_OFFSET;
/// A stroke's width; a ring's radius and its centre above the baseline.
const STROKE_WIDTH: f32 = crate::chart::CREX_WIDTH;
const RING_RADIUS: f32 = 4.5;
const RING_LIFT: f32 = 8.;

#[test]
fn crex_log_tick_is_centered_on_the_event() {
    let [tall, short] = TICK;
    assert_eq!(STROKE_WIDTH, 3.);
    assert_eq!(short.dx, -tall.dx);
    assert_eq!(short.dx - tall.dx - STROKE_WIDTH, 2.);
    assert_eq!(tall.top, 23.);
    assert!((BASELINE - short.top - (BASELINE - tall.top) * 8. / 11.).abs() < 0.0001);
}

impl Log {
    fn end(&self) -> f32 {
        if self.date.is_none() {
            now_minutes()
        } else {
            (HOURS_PER_DAY * MINUTES_PER_HOUR) as f32
        }
    }
    /// The minutes shown: (from, to) since midnight; the whole day when not zoomed.
    pub(super) fn span(&self) -> (f32, f32) {
        self.view.unwrap_or((0., self.end()))
    }

    /// Zoom by `factor` around minute `at`, keeping it under the pointer.
    pub(super) fn zoom(&mut self, at: f32, factor: f32) {
        let now = self.end();
        let (a, b) = self.span();
        let span = ((b - a) * factor).clamp(MIN_SPAN.min(now), now);
        let from = (at - (at - a) * span / (b - a)).clamp(0., (now - span).max(0.));
        self.view = if span >= now - NOW_SLACK {
            None
        } else {
            Some((from, from + span))
        };
    }

    /// Today (DESIGN.md, Charts): grey bars are all traffic, finer as it
    /// zooms; two-stroke ticks the moments Crake routed a host (merged when
    /// close, with a count); hollow circles hosts it left alone. Scroll zooms,
    /// drag moves, double-click goes back; pointing reads it.
    pub(super) fn day_chart(
        &self,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (a, b) = self.span();
        let span = (b - a).max(1.);
        let width = self.chart_geometry.get().1.max(MIN_WIDTH);
        let bin = bin_minutes(span, width - 2. * INSET);

        let bins = day_bins(
            model,
            self.date(),
            a..b,
            std::time::Duration::from_secs_f32(bin * crate::units::SECS_PER_MINUTE_F),
        );
        let max = bins.iter().map(|b| b.1).max().unwrap_or(0) as f32;

        let marks = day_marks(model, self.date(), a..b, width);

        let active = self.row_mark(&marks);
        let row_hover = self.pointed.as_ref().and(active).map(|i| marks[i].0);
        let pointed = self.hover.or(row_hover).map(|h| {
            pointed_at(
                h,
                &marks,
                &bins,
                Scale {
                    min: a,
                    span,
                    width,
                    bin,
                    max,
                },
            )
        });

        let paint = DayPaint {
            selected_index: active,
            from: a,
            span,
            bin,
            max,
            bins: bins.clone(),
            marks: marks.iter().map(|m| (m.0, m.1)).collect(),
            hover: pointed.as_ref().map(|p| p.place),
            accent: t.accent,
            ink: t.ink,
            muted: t.muted,
            panel: t.panel,
            base: t.line_strong,
            grey: t.bars,
        };
        let geometry = self.chart_geometry.clone();
        let counts = merged_counts(&marks, a, span, t);
        let under = self.axis(pointed, t);

        div()
            .child(
                div()
                    .id("day-chart")
                    .relative()
                    .w_full()
                    .h(px(CHART_HEIGHT))
                    .cursor_crosshair()
                    .track_focus(&self.plot)
                    .on_key_down(cx.listener(|this, event: &gpui_kit::KeyDownEvent, _, cx| {
                        this.chart_key(&event.keystroke.key, cx);
                    }))
                    .on_scroll(cx.listener(|this, e: &gpui_kit::ScrollEvent, _, cx| {
                        let (left, width) = this.chart_geometry.get();
                        if width <= 2. * crate::chart::INSET {
                            return;
                        }
                        let dy = f32::from(e.delta.pixel_delta(px(20.)).y);
                        if dy == 0. {
                            return;
                        }
                        let (a, b) = this.span();
                        let at =
                            a + (b - a) * ((f32::from(e.position.x) - left) / width).clamp(0., 1.);
                        this.zoom(at, if dy > 0. { ZOOM_IN } else { ZOOM_OUT });
                        cx.stop_propagation();
                        cx.notify();
                    }))
                    .on_mouse_down(
                        gpui_kit::MouseButton::Left,
                        cx.listener(|this, e: &gpui_kit::MouseDownEvent, window, cx| {
                            window.focus(&this.plot, cx);
                            if e.click_count >= 2 {
                                this.view = None;
                                this.drag = None;
                            } else {
                                this.drag = Some((f32::from(e.position.x), this.span()));
                            }
                            cx.stop_propagation();
                            cx.notify();
                        }),
                    )
                    .on_mouse_up(
                        gpui_kit::MouseButton::Left,
                        cx.listener(|this, e: &gpui_kit::MouseUpEvent, _, cx| {
                            this.release_plot(e.position.x, cx)
                        }),
                    )
                    .on_mouse_move(cx.listener(|this, e: &gpui_kit::MouseMoveEvent, _, cx| {
                        let (left, width) = this.chart_geometry.get();
                        if width <= 2. * crate::chart::INSET {
                            return;
                        }
                        let x = f32::from(e.position.x);
                        if let (Some((x0, (a0, b0))), true) = (this.drag, e.dragging()) {
                            let span = b0 - a0;
                            let now = this.end();
                            let from =
                                (a0 - span * (x - x0) / width).clamp(0., (now - span).max(0.));
                            if this.view.is_some() {
                                this.view = Some((from, from + span));
                            }
                        }
                        let (a, b) = this.span();
                        this.hover = Some(
                            a + (b - a) * ((x - left - INSET) / (width - 2. * INSET)).clamp(0., 1.),
                        );
                        cx.notify();
                    }))
                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                        if !*hovered {
                            this.hover = None;
                            cx.notify();
                        }
                    }))
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                geometry
                                    .set((f32::from(bounds.left()), f32::from(bounds.size.width)));
                            },
                            move |bounds, _, window, _| paint_day(bounds, window, &paint),
                        )
                        .size_full(),
                    )
                    .child(counts)
                    .test_support(),
            )
            .child(
                div()
                    .h(px(22.))
                    .mt(px(2.))
                    .flex()
                    .items_baseline()
                    .child(under),
            )
            // The hint only while the pointer is over the chart: a permanent
            // instruction line under it read as clutter. It takes no room,
            // and at the right end it clears the day's line.
            .child(
                div()
                    .absolute()
                    .bottom(px(4.))
                    .right_0()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(t.muted)
                    .child("Scroll to zoom \u{b7} drag to move")
                    .with_spring(
                        "zoom-hint",
                        crate::motion::toward(self.hover.is_some() || row_hover.is_some()),
                        |hint, phase| hint.opacity(phase.0),
                    ),
            )
    }
}

impl Log {
    fn axis(&self, pointed: Option<Pointed>, t: &Theme) -> Div {
        let mono = |text: String| {
            div()
                .font_family(fonts::MONO)
                .text_size(px(11.))
                .text_color(t.muted)
                .child(text)
        };
        let axis = div().flex().items_center().w_full().gap(px(8.));
        if let Some(pointed) = pointed {
            return axis.pr(px(188.)).child(mono(pointed.time_text)).child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_size(px(13.))
                    .text_color(t.ink)
                    .child(pointed.text),
            );
        }
        let (a, b) = self.span();
        let step = if b - a > WIDE {
            crate::units::MINUTES_PER_HOUR_F
        } else {
            FINE
        };
        let mid = ((a + b) / 2. / step).round() * step;
        let end = if self.date.is_none() && (b - self.end()).abs() < NOW_SLACK {
            "now".to_owned()
        } else {
            hm(b)
        };
        axis.justify_between()
            .child(mono(hm(a)))
            .child(mono(hm(mid)))
            .child(mono(end))
    }
}

/// "09:14".
pub(super) fn hm(minutes: f32) -> String {
    let m = minutes.max(0.).round() as u32;
    let per_hour = MINUTES_PER_HOUR as u32;
    format!("{:02}:{:02}", m / per_hour, m % per_hour)
}

/// The finest bar size that keeps bars about 6 px apart.
pub(super) fn bin_minutes(span: f32, width: f32) -> f32 {
    BIN_SIZES
        .into_iter()
        .find(|n| n / span * width >= BAR_SPACING)
        .unwrap_or(BIN_SIZES[BIN_SIZES.len() - 1])
}

// literal: the chart's drawing (DESIGN.md, Charts; design/screens/log.html)
pub(super) fn ring(
    cx: f32,
    cy: f32,
    r: f32,
    stroke: Option<f32>,
) -> Option<gpui_kit::Path<Pixels>> {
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

/// What the day chart draws: the span shown, the traffic in bins, the
/// decisions as ticks (routed) or rings (left alone), the pointer's minute.
struct DayPaint {
    selected_index: Option<usize>,
    from: f32,
    span: f32,
    bin: f32,
    max: f32,
    bins: Vec<(f32, u64)>,
    marks: Vec<(f32, bool)>,
    hover: Option<Pointing>,
    accent: gpui_kit::Rgba,
    ink: gpui_kit::Rgba,
    muted: gpui_kit::Rgba,
    panel: gpui_kit::Rgba,
    base: gpui_kit::Rgba,
    grey: gpui_kit::Rgba,
}

// literal: the chart's drawing (DESIGN.md, Charts; design/screens/log.html)
/// Draw the day chart into `bounds`.
fn paint_day(bounds: gpui_kit::Bounds<gpui_kit::Pixels>, window: &mut Window, p: &DayPaint) {
    let DayPaint {
        from: a,
        span,
        bin,
        max,
        accent,
        ink,
        muted,
        panel,
        base,
        grey,
        hover,
        ..
    } = *p;
    let (paint_bins, paint_marks) = (&p.bins, &p.marks);
    let w = f32::from(bounds.size.width);
    let (left, top) = (f32::from(bounds.left()), f32::from(bounds.top()));
    let baseline = top + BASELINE;
    let x_of = |m: f32| left + INSET + (w - 2. * INSET) * (m - a) / span;
    let scale = window.scale_factor();
    let bw = bin / span * (w - 2. * INSET) * 0.7;
    for (i, (start, bytes)) in paint_bins.iter().enumerate() {
        if *bytes == 0 {
            continue;
        }
        let h = 52. * *bytes as f32 / max;
        let duration = bin.min(a + span - start);
        let x = x_of(start + duration / 2.);
        if let Some(p) = crate::chart::bar(x, bw * duration / bin, baseline, h, scale) {
            let on = hover.is_some_and(|h| h.on == On::Bar(i));
            window.paint_path(p, if on { muted } else { grey });
        }
    }
    let on = |i: usize| hover.map_or(p.selected_index == Some(i), |h| h.on_mark(i));
    // What's pointed at wears a line around it, under every other mark.
    for (_, (m, routed)) in paint_marks.iter().enumerate().filter(|(i, _)| on(*i)) {
        let tones = crate::chart::Tones { line: base, panel };
        paint_around(point(x_of(*m), top), *routed, tones, window);
    }
    // Ticks keep clear of the bars (DESIGN.md, Charts).
    for (m, routed) in paint_marks {
        if *routed {
            let x = x_of(*m);
            for stroke in TICK {
                let tip = top + stroke.top - CLEARANCE;
                if let Some(p) = crate::chart::rounded_bar(
                    x + stroke.dx,
                    tip,
                    baseline,
                    STROKE_WIDTH + 2. * CLEARANCE,
                ) {
                    window.paint_path(p, panel);
                }
            }
        }
    }
    // The pointer's minute: a dotted hairline that stops above
    // whatever stands there.
    if let Some(h) = hover {
        let x = left + h.x;
        let end = top + h.top - 3.;
        if end - (top + 2.) >= 4. {
            let mut line = PathBuilder::stroke(px(1.)).dash_array(&[px(2.), px(3.)]);
            line.move_to(point(px(x), px(top + 2.)));
            line.line_to(point(px(x), px(end)));
            if let Ok(p) = line.build() {
                window.paint_path(p, base);
            }
        }
    }
    let mut line = PathBuilder::stroke(px(1.));
    line.move_to(point(px(left), px(baseline + 0.5)));
    line.line_to(point(px(left + w), px(baseline + 0.5)));
    if let Ok(p) = line.build() {
        window.paint_path(p, base);
    }
    // The one pointed at last: a ring is whole over its neighbours.
    let (pointed, rest): (Vec<_>, Vec<_>) =
        paint_marks.iter().enumerate().partition(|(i, _)| on(*i));
    for (i, (m, routed)) in rest.into_iter().chain(pointed) {
        let x = x_of(*m);
        if *routed {
            for stroke in TICK {
                let tip = top + stroke.top;
                let bar = crate::chart::rounded_bar(x + stroke.dx, tip, baseline, STROKE_WIDTH);
                if let Some(p) = bar {
                    window.paint_path(p, accent);
                }
            }
        } else {
            for (fill, stroke) in [(Some(panel), None), (None, Some(1.6))] {
                if let Some(p) = ring(x, baseline - RING_LIFT, RING_RADIUS, stroke) {
                    window.paint_path(p, fill.unwrap_or(if on(i) { ink } else { muted }));
                }
            }
        }
    }
}

/// The line around what's pointed at, `x` and the chart's top given: a
/// tick's, or a ring's.
fn paint_around(
    at: gpui_kit::Point<f32>,
    routed: bool,
    tones: crate::chart::Tones,
    window: &mut Window,
) {
    let baseline = at.y + BASELINE;
    if !routed {
        let center = point(at.x, baseline - RING_LIFT);
        return crate::chart::around_ring(center, RING_RADIUS, tones, window);
    }
    let edge = CLEARANCE + CONTOUR;
    let width = STROKE_WIDTH + 2. * edge;
    for stroke in TICK {
        let top = at.y + stroke.top - edge;
        if let Some(p) = crate::chart::rounded_bar(at.x + stroke.dx, top, baseline, width) {
            window.paint_path(p, tones.line);
        }
    }
}

/// Today's decisions that share a mark: (minute, routed, its entries).
pub(super) type DayMark = (f32, bool, Vec<LogEntry>);
/// A bar: (its first minute, bytes).
type DayBin = (f32, u64);

/// Today's traffic between minutes `a` and `b`, in bins of `bin` minutes:
/// (start minute, bytes).
fn day_bins(
    model: &Model,
    date: jiff::civil::Date,
    range: std::ops::Range<f32>,
    interval: std::time::Duration,
) -> Vec<DayBin> {
    let minutes_per_bin = interval.as_secs_f32() / crate::units::SECS_PER_MINUTE_F;
    let mut bins: Vec<(f32, u64)> = Vec::new();
    for sample in model.day_traffic(date) {
        let m = sample.position();
        let bytes = sample.value;
        if !range.contains(&m) {
            continue;
        }
        let start = range.start + ((m - range.start) / minutes_per_bin).floor() * minutes_per_bin;
        match bins.last_mut() {
            Some((s, sum)) if *s == start => *sum += bytes,
            _ => bins.push((start, bytes)),
        }
    }
    bins
}

// literal: the chart's drawing (DESIGN.md, Charts; design/screens/log.html)
/// Today's decisions between minutes `a` and `b`: marks less than 8 px apart
/// share one, with its entries (minute, routed, entries).
pub(super) fn day_marks(
    model: &Model,
    date: jiff::civil::Date,
    range: std::ops::Range<f32>,
    width: f32,
) -> Vec<DayMark> {
    let span = range.end - range.start;
    let mut marks: Vec<(f32, bool, Vec<LogEntry>)> = Vec::new();
    let mut first = 0.;
    for sample in model.day_events(date) {
        let m = sample.position();
        let e = sample.value;
        if m < range.start || m > range.end {
            continue;
        }
        let routed = e.kind == LogKind::Routed;
        match marks.last_mut() {
            Some(x) if x.1 == routed && (m - x.0) / span * (width - 2. * INSET) < 14. => {
                x.0 = (first + m) / 2.;
                x.2.push(e);
            }
            _ => {
                first = m;
                marks.push((m, routed, vec![e]));
            }
        }
    }
    marks
}

/// The chart's scale: its first minute, the minutes shown, its width, the bin size, the busiest bin.
#[derive(Clone, Copy)]
struct Scale {
    min: f32,
    span: f32,
    width: f32,
    bin: f32,
    max: f32,
}

impl Scale {
    /// Minute `m`, from the chart's left.
    fn x(self, m: f32) -> f32 {
        INSET + (self.width - 2. * INSET) * (m - self.min) / self.span
    }
}

/// A mark's middle, from the chart's left: between a tick's strokes, a
/// ring's centre.
fn mark_x((m, _, _): &DayMark, scale: Scale) -> f32 {
    scale.x(*m)
}

/// What the pointer at minute `h` is on: a mark close by, else that bin.
///
fn pointed_at(h: f32, marks: &[DayMark], bins: &[DayBin], scale: Scale) -> Pointed {
    let x = scale.x(h);
    let off = |mark: &DayMark| (mark_x(mark, scale) - x).abs();
    let near = marks
        .iter()
        .enumerate()
        .filter(|(_, mark)| off(mark) <= NEAR_PX)
        .min_by(|(_, p), (_, q)| off(p).total_cmp(&off(q)));
    let Some((i, mark)) = near else {
        return pointed_bin(h, bins, scale);
    };
    let (m, _, entries) = mark;
    let refs: Vec<&LogEntry> = entries.iter().collect();
    Pointed {
        time_text: hm(*m),
        text: crate::model::mark_text(&refs),
        place: Pointing {
            x: mark_x(mark, scale),
            top: top_of(mark, marks, scale),
            on: On::Mark(i),
        },
    }
}

/// What the hairline stops above: a mark's count or the line around it, or
/// the tick a ring stands under.
fn top_of(mark: &DayMark, marks: &[DayMark], scale: Scale) -> f32 {
    let tip = TICK.iter().map(|s| s.top).fold(BASELINE, f32::min) - CLEARANCE;
    let tick = |(_, _, entries): &DayMark| if entries.len() > 1 { COUNT_TOP } else { tip };
    if mark.1 {
        return tick(mark).min(tip - CONTOUR);
    }
    let ring = BASELINE - RING_LIFT - RING_RADIUS - crate::chart::LINE / 2. - CLEARANCE - CONTOUR;
    let x = mark_x(mark, scale);
    marks
        .iter()
        .filter(|m| m.1 && (mark_x(m, scale) - x).abs() <= TICK_DX + STROKE_WIDTH)
        .map(tick)
        .fold(ring, f32::min)
}

// literal: the chart's drawing (DESIGN.md, Charts; design/screens/log.html)
fn pointed_bin(h: f32, bins: &[DayBin], scale: Scale) -> Pointed {
    let Scale { bin, max, .. } = scale;
    let start = scale.min + ((h - scale.min) / bin).floor() * bin;
    let i = bins.iter().position(|x| x.0 == start);
    let bytes = i.map_or(0, |i| bins[i].1);
    let time_text = if bin > 1. {
        format!("{}\u{2013}{}", hm(start), hm(start + bin))
    } else {
        hm(start)
    };
    let text = match (bytes, bin > 1.) {
        (0, _) => "No traffic".to_owned(),
        (b, true) => format!(
            "{} of traffic in {} minutes",
            crate::model::human_bytes(b),
            bin
        ),
        (b, false) => format!("{} of traffic", crate::model::human_bytes(b)),
    };
    let top = if bytes > 0 {
        BASELINE - 52. * bytes as f32 / max
    } else {
        BASELINE + 3.
    };
    Pointed {
        time_text,
        text,
        place: Pointing {
            x: scale.x(start + bin / 2.),
            top,
            on: i.map_or(On::Nothing, On::Bar),
        },
    }
}

/// Above ticks that stand for several decisions: how many, in accent.
fn merged_counts(marks: &[(f32, bool, Vec<LogEntry>)], from: f32, span: f32, t: &Theme) -> Div {
    let mut counts = div()
        .absolute()
        .top_0()
        .left(px(INSET))
        .right(px(INSET))
        .h_full();
    for (m, routed, entries) in marks {
        if entries.len() > 1 {
            counts = counts.child(
                div()
                    .absolute()
                    // practices-allow pop: a recorded decision never changes kind
                    .top(if *routed { px(4.) } else { px(52.) })
                    .left(gpui_kit::relative(((m - from) / span).clamp(0., 1.)))
                    .ml(px(-10.))
                    .w(px(20.))
                    .flex()
                    .justify_center()
                    .font_family(fonts::MONO)
                    .text_size(px(11.))
                    .line_height(px(12.))
                    // practices-allow pop: a recorded decision never changes kind
                    .text_color(if *routed { t.accent } else { t.ink })
                    .child(entries.len().to_string()),
            );
        }
    }
    counts
}
