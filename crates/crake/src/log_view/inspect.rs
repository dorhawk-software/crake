//! Select a decision from the day chart without silently clearing a search.
use super::*;
use day_chart::{DayMark, INSET};

const TOLERANCE: f32 = 9.;
const DRAG: f32 = 4.;
const SEPARATION: f32 = 22.;

#[derive(Clone, Copy)]
enum Action {
    ZoomIn,
    ZoomOut,
    Whole,
    Earlier,
    Later,
    Open,
}

struct Binding {
    key_name: &'static str,
    action: Action,
}

const KEYS: &[Binding] = &[
    Binding {
        key_name: "+",
        action: Action::ZoomIn,
    },
    Binding {
        key_name: "=",
        action: Action::ZoomIn,
    },
    Binding {
        key_name: "-",
        action: Action::ZoomOut,
    },
    Binding {
        key_name: "home",
        action: Action::Whole,
    },
    Binding {
        key_name: "escape",
        action: Action::Whole,
    },
    Binding {
        key_name: "left",
        action: Action::Earlier,
    },
    Binding {
        key_name: "right",
        action: Action::Later,
    },
    Binding {
        key_name: "enter",
        action: Action::Open,
    },
];

fn mark_time(timestamp_text: &str) -> jiff::Timestamp {
    timestamp_text
        .parse()
        .expect("day_events already parsed this timestamp")
}

impl Log {
    pub(super) fn filtered(&mut self) {
        self.motion.replace();
        self.opened.clear();
        self.destination = None;
        self.hidden = None;
        self.hover = None;
        self.pointed = None;
        self.days_scroll.set_offset(Default::default());
    }

    pub(super) fn link_chart(&mut self, model: &Model) {
        self.linked.clear();
        let Some(at) = self.hover else { return };
        let (a, b) = self.span();
        let width = self.chart_geometry.get().1;
        let marks = day_chart::day_marks(model, self.date(), a..b, width);
        if let Some((_, _, entries)) = marks
            .into_iter()
            .find(|(m, _, _)| (m - at).abs() * (width - 2. * INSET) / (b - a) <= TOLERANCE)
        {
            self.linked.extend(entries.iter().map(|e| mark_time(&e.ts)));
        }
    }

    pub(super) fn row_mark(&self, marks: &[DayMark]) -> Option<usize> {
        let key = self
            .pointed
            .as_ref()
            .or_else(|| self.opened.iter().next())?;
        marks
            .iter()
            .position(|(_, _, entries)| entries.iter().any(|e| mark_time(&e.ts) == key.at))
    }

    fn marks(&self, cx: &Context<Self>) -> Vec<DayMark> {
        let (a, b) = self.span();
        day_chart::day_marks(
            self.model.read(cx),
            self.date(),
            a..b,
            self.chart_geometry.get().1,
        )
    }

    pub(super) fn release_plot(&mut self, position: Pixels, cx: &mut Context<Self>) {
        let Some((down, _)) = self.drag.take() else {
            return;
        };
        let x = f32::from(position);
        if (down - x).abs() > DRAG {
            return;
        }
        let (left, width) = self.chart_geometry.get();
        let (a, b) = self.span();
        let hit = self.marks(cx).into_iter().find(|(minute, _, _)| {
            let center = left + INSET + (width - 2. * INSET) * (minute - a) / (b - a);
            (x - center).abs() <= TOLERANCE
        });
        if let Some(mark) = hit {
            self.pick(mark, cx);
        }
    }

    pub(super) fn chart_key(&mut self, key_name: &str, cx: &mut Context<Self>) {
        let (a, b) = self.span();
        let at = self.hover.unwrap_or(b);
        let Some(binding) = KEYS.iter().find(|binding| binding.key_name == key_name) else {
            return;
        };
        match binding.action {
            Action::ZoomIn => self.zoom((a + b) / 2., 1. / 2.),
            Action::ZoomOut => self.zoom((a + b) / 2., 2.),
            Action::Whole => self.view = None,
            Action::Earlier => self.step(false, cx),
            Action::Later => self.step(true, cx),
            Action::Open => {
                let nearest = self
                    .marks(cx)
                    .into_iter()
                    .min_by(|p, q| (p.0 - at).abs().total_cmp(&(q.0 - at).abs()));
                if let Some(mark) = nearest {
                    self.pick(mark, cx);
                }
            }
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn step(&mut self, right: bool, cx: &Context<Self>) {
        let (a, b) = self.span();
        let at = self.hover.unwrap_or(b);
        let bin = day_chart::bin_minutes(b - a, self.chart_geometry.get().1 - 2. * INSET);
        let bars = std::iter::successors(Some(a), |m| Some(m + bin)).take_while(|m| *m < b);
        let stops = self.marks(cx).into_iter().map(|m| m.0).chain(bars);
        self.hover = stops
            .filter(|m| if right { *m > at } else { *m < at })
            .min_by(|p, q| (*p - at).abs().total_cmp(&(*q - at).abs()))
            .or(self.hover);
    }

    fn pick(&mut self, (minute, _, entries): DayMark, cx: &mut Context<Self>) {
        let (a, b) = self.span();
        let stamps = entries.iter().map(|e| mark_time(&e.ts)).collect::<Vec<_>>();
        if stamps.len() > 1 && b - a > MIN_SPAN {
            let gap = stamps
                .iter()
                .zip(stamps.iter().skip(1))
                .map(|(x, y)| y.duration_since(*x).as_secs_f32())
                .fold(f32::INFINITY, f32::min);
            let span = (gap / crate::units::SECS_PER_MINUTE_F
                * (self.chart_geometry.get().1 - 2. * INSET)
                / SEPARATION)
                .floor()
                .clamp(MIN_SPAN, b - a);
            let start = (minute - span / 2.).round().clamp(a, b - span);
            self.view = Some((start, start + span));
            self.hover = None;
        } else {
            self.select_stamp(stamps[0], cx);
        }
        cx.notify();
    }

    fn select_stamp(&mut self, at: jiff::Timestamp, cx: &mut Context<Self>) {
        let day = self.current_day(cx);
        let groups = groups::fold(day.rows, &self.model.read(cx).log, self.repeats);
        let Some(row) = groups
            .iter()
            .find(|r| r.at == at || r.attempts.iter().any(|(stamp, _)| *stamp == at))
        else {
            self.hidden = Some(at);
            return;
        };
        self.hidden = None;
        self.destination = Some(at);
        self.jump = true;
        self.opened.clear();
        self.opened.insert(rows::RowKey::of(&day.title, row));
    }

    pub(super) fn reveal(&self, at: jiff::Timestamp, t: &Theme, cx: &mut Context<Self>) -> Div {
        let time = at
            .to_zoned_datetime(jiff::tz::TimeZone::system())
            .strftime("%H:%M");
        div()
            .flex()
            .px(px(20.))
            .gap(px(12.))
            .items_center()
            .text_color(t.muted)
            .child(format!("The filters hide the {time} entry."))
            .child(
                outline_button("reveal", "Clear filters and show", px(30.), t)
                    .px(px(10.))
                    .keys()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.go_to(at, window, cx);
                        this.select_stamp(at, cx);
                    }))
                    .test_support(),
            )
    }
}
