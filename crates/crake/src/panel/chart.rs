//! The panel's “Last hour”: direct traffic, and a tick where Crake routed.

use super::*;

/// The last hour, in minutes; its middle label sits halfway.
const HOUR: f32 = crate::units::MINUTES_PER_HOUR_F;
const HALFWAY: f32 = 0.5;
/// A new tick grows in two beats: each stroke over this many ms, the second
/// starting a little after the first (CLAUDE.md, 7c).
const TICK_GROWS: Duration = Duration::from_millis(260);
const SECOND_STROKE_AFTER: Duration = Duration::from_millis(90);

impl Panel {
    /// "Last hour" (DESIGN.md, Charts): grey bars are how much traffic went
    /// direct per minute, the marks Crake's decisions (`crate::timeline`,
    /// shared with tunnel detail). A new tick grows from the baseline, one
    /// stroke after the other.
    pub(super) fn chart(
        &self,
        model: &Model,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let marks = model.marks();
        let now_minute = crate::units::epoch_minute();
        let bars: Vec<(f32, u64)> = model
            .traffic
            .iter()
            .filter(|(m, _)| now_minute.saturating_sub(*m) <= crate::units::MINUTES_PER_HOUR)
            .map(|(m, bytes)| ((now_minute - m) as f32, *bytes))
            .collect();
        let grown = marks
            .iter()
            .map(|m| match self.motion.arrival(&m.ts) {
                Some(at) => [
                    Run::new(at, TICK_GROWS).eased(window, cx),
                    Run::new(at + SECOND_STROKE_AFTER, TICK_GROWS).eased(window, cx),
                ],
                None => [1., 1.],
            })
            .collect();
        let timeline = crate::timeline::Timeline {
            span: HOUR,
            bars,
            bin: 1.,
            marks,
            grown,
            words: Box::new(|b| format!("{} went direct", crate::model::human_bytes(b))),
            nothing: "Nothing went direct".into(),
            axis: vec![
                (0., crate::timeline::clock(HOUR)),
                (HALFWAY, crate::timeline::clock(HOUR / 2.)),
                (1., "now".into()),
            ],
            shape: crate::timeline::LAST_HOUR,
        };
        div()
            .px(px(18.))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Last hour"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .text_size(px(12.))
                            .text_color(t.muted)
                            .gap(px(5.))
                            .child(bar(px(10.), t.bars))
                            .child("direct")
                            .child(
                                div()
                                    .ml(px(8.))
                                    .flex()
                                    .items_end()
                                    .gap(px(2.))
                                    .child(bar(px(11.), t.accent))
                                    .child(bar(px(8.), t.accent)),
                            )
                            .child("routed")
                            .child(
                                div()
                                    .ml(px(8.))
                                    .size(px(9.))
                                    .rounded_full()
                                    .border_1()
                                    .border_color(t.muted),
                            )
                            .child("left alone"),
                    ),
            )
            .child(timeline.element(&self.chart_hover, t, cx, |p| &mut p.chart_hover))
    }
}

/// A bar of the chart, in its legend.
fn bar(height: gpui_kit::Pixels, color: gpui_kit::Rgba) -> Div {
    div().w(px(3.)).h(height).rounded_t(px(1.5)).bg(color)
}
