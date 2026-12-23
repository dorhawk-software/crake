//! The log's day chart: traffic and decisions through the day, zoomable.

use super::*;
use gpui_kit::AnimationExt as _;

use crate::chart::{CLEARANCE, CONTOUR, On, Pointed, Pointing};
use crate::units::{HOURS_PER_DAY, MINUTES_PER_HOUR, minutes_today as now_minutes};

/// Within half a minute of now (or of the whole day) counts as "now".
const NOW_SLACK: f32 = 0.5;
/// The chart's width until it's been measured.
const MIN_WIDTH: f32 = 900.;
/// Round times to label the axis with, in minutes: 6 h down to 1 min.
const LABEL_STEPS: [f32; 8] = [360., 120., 60., 30., 15., 10., 5., 1.];
/// A wheel step narrows or widens the shown span by this much.
const ZOOM_IN: f32 = 0.8;
const ZOOM_OUT: f32 = 1.25;
/// Bar sizes to choose from, in minutes, finest first; bars stay at least
/// BAR_SPACING pixels apart.
const BIN_SIZES: [f32; 6] = [1., 2., 5., 10., 15., 30.];
const BAR_SPACING: f32 = 6.;
/// The pointer is on a mark within this many pixels of its middle.
const NEAR_PX: f32 = 6.;
/// A merged tick's count: its top.
const COUNT_TOP: f32 = 6.;

// literal: the chart's drawing (DESIGN.md, Charts; design/screens/log.html)
/// A tick's stroke: right of its moment, its tip from the chart's top.
struct Stroke {
    dx: f32,
    top: f32,
}
// literal: the chart's drawing
const TICK: [Stroke; 2] = [Stroke { dx: 0., top: 24. }, Stroke { dx: 4.5, top: 33. }];
/// How far right of its moment a tick's middle is.
const TICK_DX: f32 = 2.25;
/// A stroke's width; a ring's radius and its centre above the baseline.
const STROKE_WIDTH: f32 = 3.;
const RING_RADIUS: f32 = 4.;
const RING_LIFT: f32 = 8.;

impl Log {
    /// The minutes shown: (from, to) since midnight; the whole day when not zoomed.
    pub(super) fn span(&self) -> (f32, f32) {
        self.view.unwrap_or((0., now_minutes()))
    }

    /// Zoom by `factor` around minute `at`, keeping it under the pointer.
    pub(super) fn zoom(&mut self, at: f32, factor: f32) {
        let now = now_minutes();
        let (a, b) = self.span();
        let span = ((b - a) * factor).clamp(MIN_SPAN.min(now), now);
        let from = (at - (at - a) * span / (b - a)).clamp(0., (now - span).max(0.));
        self.view = if span >= now - NOW_SLACK {
            None
        } else {
            Some((from, from + span))
        };
    }

    /// "Today", its summary, and when zoomed what's shown with Whole day.
    pub(super) fn today_head(
        &self,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (a, b) = self.span();
        let mut head = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .text_size(px(18.))
                    .font_weight(FontWeight::BOLD)
                    .child("Today"),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(t.muted)
                    .child(model.today_summary()),
            )
            .child(div().flex_1());
        if self.view.is_some() {
            let bin = bin_minutes(b - a, self.chart_geometry.get().1.max(MIN_WIDTH));
            let bars = if bin as i32 == 1 {
                "1-minute bars".to_owned()
            } else {
                format!("{bin}-minute bars")
            };
            head = head
                .child(
                    div()
                        .font_family(fonts::MONO)
                        .text_size(px(13.))
                        .text_color(t.muted)
                        .child(format!("{}\u{2013}{} \u{b7} {bars}", hm(a), hm(b))),
                )
                .child(
                    outline_button("whole-day", "Whole day", px(30.), t)
                        .px(px(10.))
                        .text_size(px(13.))
                        .keys()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.view = None;
                            cx.notify();
                        })),
                );
        }
        head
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
        let x_frac = |m: f32| (m - a) / span;
        let bin = bin_minutes(span, width);

        let bins = day_bins(model, a, b, bin);
        let max = bins.iter().map(|b| b.1).max().unwrap_or(0) as f32;

        let marks = day_marks(model, a, b, span, width);

        let pointed = self.hover.map(|h| {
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
        let mono = |s: String| {
            div()
                .font_family(fonts::MONO)
                .text_size(px(11.))
                .text_color(t.muted)
                .child(s)
        };

        let counts = merged_counts(&marks, a, span, t);

        // Under the chart: round times, or one line about what's pointed at.
        let now = now_minutes();
        let label = |m: f32| {
            if (m - now).abs() < NOW_SLACK {
                "now".to_owned()
            } else {
                hm(m)
            }
        };
        let under = match &pointed {
            Some(Pointed {
                time_text, text, ..
            }) => div()
                .flex()
                .items_baseline()
                .gap(px(8.))
                .min_w_0()
                .child(mono(time_text.clone()))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(px(13.))
                        .text_color(t.ink)
                        .child(text.clone()),
                ),
            None => {
                let step = LABEL_STEPS
                    .into_iter()
                    .find(|s| span / s >= 2.)
                    .unwrap_or(1.);
                let mid = ((a + b) / 2. / step).round() * step;
                div()
                    .relative()
                    .w_full()
                    .h(px(16.))
                    .child(div().absolute().left_0().child(mono(label(a))))
                    .child(
                        div()
                            .absolute()
                            .left(gpui_kit::relative(x_frac(mid)))
                            .ml(px(-20.))
                            .w(px(40.))
                            .flex()
                            .justify_center()
                            .child(mono(hm(mid))),
                    )
                    .child(div().absolute().right_0().child(mono(label(b))))
            }
        };

        div()
            .mt(px(10.))
            .child(
                div()
                    .id("day-chart")
                    .relative()
                    .w_full()
                    .h(px(CHART_HEIGHT - 20.))
                    .cursor_grab()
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
                        cx.listener(|this, e: &gpui_kit::MouseDownEvent, _, cx| {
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
                        cx.listener(|this, _, _, _| this.drag = None),
                    )
                    .on_mouse_move(cx.listener(|this, e: &gpui_kit::MouseMoveEvent, _, cx| {
                        let (left, width) = this.chart_geometry.get();
                        if width <= 2. * crate::chart::INSET {
                            return;
                        }
                        let x = f32::from(e.position.x);
                        if let (Some((x0, (a0, b0))), true) = (this.drag, e.dragging()) {
                            let span = b0 - a0;
                            let now = now_minutes();
                            let from =
                                (a0 - span * (x - x0) / width).clamp(0., (now - span).max(0.));
                            if this.view.is_some() {
                                this.view = Some((from, from + span));
                            }
                        }
                        let (a, b) = this.span();
                        this.hover = Some(a + (b - a) * ((x - left) / width).clamp(0., 1.));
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
                    .child(counts),
            )
            .child(
                div()
                    .h(px(18.))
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
                    .top_full()
                    .right_0()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(t.muted)
                    .child("Scroll to zoom \u{b7} drag to move")
                    .with_spring(
                        "zoom-hint",
                        crate::motion::toward(self.hover.is_some()),
                        |hint, phase| hint.opacity(phase.0),
                    ),
            )
    }
}

/// "09:14".
pub(super) fn hm(minutes: f32) -> String {
    let m = minutes.max(0.).round() as u32;
    let per_hour = MINUTES_PER_HOUR as u32;
    let last_hour = HOURS_PER_DAY as u32 - 1;
    format!("{:02}:{:02}", (m / per_hour).min(last_hour), m % per_hour)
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
    let x_of = |m: f32| left + 2. + (w - 4.) * (m - a) / span;
    let scale = window.scale_factor();
    // Bars about half their spacing wide, 2 to 8 px.
    let bw = (bin / span * w * 0.55).clamp(2., 8.);
    for (i, (start, bytes)) in paint_bins.iter().enumerate() {
        if *bytes == 0 {
            continue;
        }
        let h = 2. + 21. * (*bytes as f32 / max).sqrt();
        let x = x_of(start + bin / 2.);
        if x < left || x > left + w {
            continue;
        }
        if let Some(p) = crate::chart::bar(x, bw, baseline, h, scale) {
            let on = hover.is_some_and(|h| h.on == On::Bar(i));
            window.paint_path(p, if on { muted } else { grey });
        }
    }
    let on = |i: usize| hover.is_some_and(|h| h.on_mark(i));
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
                if let Some(p) = crate::chart::rounded_bar(x + stroke.dx, tip, baseline, 6.) {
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
type DayMark = (f32, bool, Vec<LogEntry>);
/// A bar: (its first minute, bytes).
type DayBin = (f32, u64);

/// Today's traffic between minutes `a` and `b`, in bins of `bin` minutes:
/// (start minute, bytes).
fn day_bins(model: &Model, a: f32, b: f32, bin: f32) -> Vec<(f32, u64)> {
    let mut bins: Vec<(f32, u64)> = Vec::new();
    for (m, bytes) in model.today_traffic() {
        if m < a - bin || m > b {
            continue;
        }
        let start = (m / bin).floor() * bin;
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
fn day_marks(
    model: &Model,
    a: f32,
    b: f32,
    span: f32,
    width: f32,
) -> Vec<(f32, bool, Vec<LogEntry>)> {
    let mut marks: Vec<(f32, bool, Vec<LogEntry>)> = Vec::new();
    for (m, e) in model.today_events() {
        if m < a || m > b {
            continue;
        }
        let routed = e.kind == LogKind::Routed;
        match marks.iter_mut().rev().find(|x| x.1 == routed) {
            Some(x) if (m - x.0) / span * width < 8. => {
                x.0 = m;
                x.2.push(e);
            }
            _ => marks.push((m, routed, vec![e])),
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
        crate::chart::INSET + (self.width - 2. * crate::chart::INSET) * (m - self.min) / self.span
    }
}

/// A mark's middle, from the chart's left: between a tick's strokes, a
/// ring's centre.
fn mark_x((m, routed, _): &DayMark, scale: Scale) -> f32 {
    scale.x(*m) + if *routed { TICK_DX } else { 0. }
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
    let start = (h / bin).floor() * bin;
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
        BASELINE - (2. + 21. * (bytes as f32 / max).sqrt())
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
    let mut counts = div().absolute().top_0().left_0().size_full();
    for (m, routed, entries) in marks {
        if *routed && entries.len() > 1 {
            counts = counts.child(
                div()
                    .absolute()
                    .top(px(4.))
                    .left(gpui_kit::relative(((m - from) / span).clamp(0., 1.)))
                    .ml(px(-8.))
                    .w(px(20.))
                    .flex()
                    .justify_center()
                    .font_family(fonts::MONO)
                    .text_size(px(11.))
                    .line_height(px(12.))
                    .text_color(t.accent)
                    .child(entries.len().to_string()),
            );
        }
    }
    counts
}
