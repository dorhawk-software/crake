//! Tunnel detail: “Today through X”, traffic and the hosts learned today.

use super::*;

impl TunnelDetail {
    /// "Today through ACME": traffic through it (grey bars) and its
    /// decisions (ticks, circles), midnight to now: the panel's timeline
    /// (`crate::timeline`) at a day's span.
    pub(super) fn chart(
        &self,
        display_name: &str,
        marks: Vec<crate::model::Mark>,
        traffic: &[(f32, u64)],
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let now = now_minutes();
        let total: u64 = traffic.iter().map(|x| x.1).sum();
        let start = first_hour(Minute(now), traffic, &marks);
        let span = (now - start).max(1.);
        // About one bar per PX_PER_BAR of the design's width.
        let bin = (span / (DESIGN_WIDTH / PX_PER_BAR)).max(1.);
        let bars = bars(traffic, Minute(start), Minute(now), Interval(bin));
        let since = format!("{:02}:00", (start / HOUR) as u32);
        let axis = vec![
            (0., since.clone()),
            (MIDPOINT, crate::timeline::clock(span / 2.)),
            (1., crate::timeline::clock(0.)),
        ];
        let name = display_name.to_owned();
        let timeline = crate::timeline::Timeline {
            span,
            bars,
            bin,
            grown: Vec::new(),
            marks,
            words: Box::new(move |b| format!("{} through {name}", crate::model::human_bytes(b))),
            nothing: format!("Nothing through {display_name}"),
            axis,
            shape: crate::timeline::TODAY,
        };
        let buttons = self.events(&timeline, cx);
        let chosen = self.chosen(&timeline.marks);
        let legend = self.legend(chosen, t, cx);
        let mut hover = self.chart_hover.clone();
        hover.selected = self.selected;
        div()
            .py(px(16.))
            .border_b_1()
            .border_color(t.line)
            .child(heading(
                format!("Through {display_name} since {since}"),
                total,
            ))
            .child(
                div()
                    .relative()
                    .child(timeline.element(&hover, t, cx, |d| &mut d.chart_hover))
                    .children(buttons),
            )
            .child(legend)
    }

    fn chosen<'a>(&self, marks: &'a [crate::model::Mark]) -> Option<&'a crate::model::Mark> {
        let at = self.selected?;
        marks.iter().find(|m| m.entries.contains(&at))
    }

    fn events(
        &self,
        timeline: &crate::timeline::Timeline,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        timeline
            .marks
            .iter()
            .enumerate()
            .map(|(i, m)| {
                // practices-allow types: Mark entries are a chronological Vec of timestamps, not a map
                let at = *m.entries.last().expect("a mark starts with a decision");
                let fraction = timeline.fraction(m, DESIGN_WIDTH);
                div()
                    .id(("history-event", i))
                    .absolute()
                    .top(px(8.))
                    .h(px(87.))
                    .left(gpui_kit::relative(fraction))
                    .ml(px(-14.))
                    .w(px(28.))
                    .cursor_pointer()
                    .keys()
                    .on_click(cx.listener(move |this, _, _, cx| this.select(at, cx)))
                    .test_support()
                    .into_any_element()
            })
            .collect()
    }

    fn select(&mut self, at: jiff::Timestamp, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let entry = model
            .log
            .iter()
            .find(|e| e.tunnel.as_ref() == Some(&self.tunnel) && e.ts.parse().ok() == Some(at));
        self.shown_host = entry.and_then(|e| e.hosts.first()).cloned();
        self.selected = Some(at);
        self.tab = Tab::Learned;
        cx.notify();
    }

    fn legend(&self, mark: Option<&crate::model::Mark>, t: &Theme, cx: &mut Context<Self>) -> Div {
        let text = mark.map_or_else(
            || "Each pair marks a host Crake routed. Pick one to see why.".to_owned(),
            |m| format!("{} · {}", m.time, m.text),
        );
        div()
            .mt(px(8.))
            .min_h(px(32.))
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(px(13.))
            .text_color(t.muted)
            .child(hosts::icon("crake/mark-routed.svg", t.accent))
            .child(div().flex_1().min_w_0().child(text))
            .when_some(mark.and(self.selected), |d, at| {
                d.child(
                    crate::controls::action("history-log", "Show in log", t)
                        .keys()
                        .on_click(cx.listener(move |this, _, _, _| this.ask(Request::LogAt(at))))
                        .test_support(),
                )
                .child(
                    crate::controls::action("history-close", "Close", t)
                        .keys()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.selected = None;
                            this.shown_host = None;
                            cx.notify();
                        }))
                        .test_support(),
                )
            })
    }
}

/// Today's minutes of a tunnel's traffic: (minutes since midnight, bytes).
pub(super) fn today(minutes: Option<&Vec<(u64, u64)>>) -> Vec<(f32, u64)> {
    let midnight = crate::units::midnight_minute();
    minutes
        .map(|v| {
            v.iter()
                .filter(|(m, _)| *m >= midnight)
                .map(|(m, b)| ((m - midnight) as f32, *b))
                .collect()
        })
        .unwrap_or_default()
}

pub(super) use crate::units::minutes_today as now_minutes;

pub(super) const DESIGN_WIDTH: f32 = 850.;
const PX_PER_BAR: f32 = 10.;
const HOUR: f32 = crate::units::MINUTES_PER_HOUR_F;

const MIDPOINT: f32 = 0.5;
type MinuteBytes = (f32, u64);

fn heading(title: String, total_bytes: u64) -> Div {
    div()
        .flex()
        .items_baseline()
        .justify_between()
        .child(
            div()
                .text_size(px(16.))
                .line_height(px(22.))
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::BOLD)
                .child(title),
        )
        .child(
            div()
                .flex_none()
                .child(crate::model::human_bytes(total_bytes)),
        )
}

struct Minute(f32);
struct Interval(f32);

fn bars(
    traffic: &[MinuteBytes],
    Minute(start_minutes): Minute,
    Minute(now_minutes): Minute,
    Interval(bin_minutes): Interval,
) -> Vec<MinuteBytes> {
    let mut bins: Vec<MinuteBytes> = Vec::new();
    for (m, bytes) in traffic {
        let start = start_minutes + ((m - start_minutes) / bin_minutes).floor() * bin_minutes;
        match bins.last_mut() {
            Some((s, sum)) if *s == start => *sum += bytes,
            _ => bins.push((start, *bytes)),
        }
    }
    bins.into_iter()
        .map(|(start, bytes)| ((now_minutes - start - bin_minutes / 2.).max(0.), bytes))
        .collect()
}

fn first_hour(
    Minute(now_minutes): Minute,
    traffic: &[MinuteBytes],
    marks: &[crate::model::Mark],
) -> f32 {
    let first = traffic
        .iter()
        .filter(|(_, bytes)| *bytes > 0)
        .map(|(minute, _)| *minute)
        .chain(marks.iter().map(|m| now_minutes - m.ago))
        .reduce(f32::min)
        .unwrap_or_default();
    (first.max(0.) / HOUR).floor() * HOUR
}
