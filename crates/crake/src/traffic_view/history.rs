//! Inspect the previous five minutes without changing the route filter.
use super::*;

impl Traffic {
    pub(super) fn strip(
        &self,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let bars = strip::bars(&model.live.history, Instant::now());
        let ticks =
            strip::ticks(&model.marks_within(strip::SPAN_MINUTES, None, strip::MERGE_MINUTES));
        let colours = colours(t);
        let geometry = self.chart_hover.geometry.clone();
        let slot = self.chart_hover.at.map(|ago| {
            strip::slot(Duration::from_secs_f32(
                ago * crate::units::SECS_PER_MINUTE_F,
            ))
        });
        let readout = slot.map(|i| {
            let (d, v) = bars[i];
            format!(
                "{} · {} direct · {} through tunnels",
                crate::timeline::clock(strip::ago(i)),
                rate(d),
                rate(v)
            )
        });
        crate::timeline::Hover::track(
            div().id("flow-strip"),
            crate::model::live::HISTORY,
            cx,
            |v| &mut v.chart_hover,
        )
        .cursor_crosshair()
        .px(px(SIDE))
        .py(px(12.))
        .border_y_1()
        .border_color(t.line)
        .child(heading(t, readout))
        .child(
            div().mb(px(4.)).h(px(strip::HEIGHT)).w_full().child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        geometry.set((bounds.left().into(), bounds.size.width.into()));
                        if let Some(i) = slot {
                            strip::highlight(i, bounds, colours.accent, window);
                        }
                        strip::paint(&bars, &ticks, bounds, colours, window);
                    },
                )
                .size_full(),
            ),
        )
        .child(axis(t.muted))
        .test_support()
    }
}

fn colours(t: &Theme) -> strip::Colours {
    strip::Colours {
        tunnels: t.muted,
        direct: t.bars,
        baseline: t.line_strong,
        accent: t.accent,
        undone: t.muted,
        panel: t.panel,
    }
}

fn heading(t: &Theme, text: Option<String>) -> Div {
    let legend = |color, label: &'static str| {
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .child(div().w(px(4.)).h(px(10.)).bg(color))
            .child(label)
    };
    div()
        .flex()
        .items_center()
        .justify_between()
        .font_weight(FontWeight::BOLD)
        .child("Last 5 minutes")
        .children(text.map(|s| div().text_size(px(12.)).text_color(t.accent).child(s)))
        .child(
            div()
                .flex()
                .gap(px(8.))
                .text_size(px(12.))
                .font_weight(FontWeight::NORMAL)
                .text_color(t.muted)
                .child(legend(t.bars, "direct"))
                .child(legend(t.muted, "through tunnels"))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            gpui_kit::svg()
                                .path("crake/mark-routed.svg")
                                .size(px(12.))
                                .text_color(t.accent),
                        )
                        .child("routed"),
                ),
        )
}
fn axis(muted: gpui_kit::Rgba) -> Div {
    div()
        .mt(px(0.))
        .line_height(px(16.))
        .flex()
        .justify_between()
        .font_family(fonts::MONO)
        .text_size(px(12.))
        .text_color(muted)
        .child(crate::timeline::clock(strip::SPAN_MINUTES))
        .child("now")
}
