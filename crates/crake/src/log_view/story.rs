//! The illustrated explanation replaces the reason under a decision.
use super::*;

fn picture(r: &Row, t: &Theme) -> Div {
    let layer = |path: &'static str, color| {
        svg()
            .path(path)
            .absolute()
            .inset_0()
            .size_full()
            .text_color(color)
    };
    let (wire, symbol) = match r.kind {
        LogKind::Undone => ("crake/log-direct.svg", "crake/log-arrow.svg"),
        LogKind::LeftAlone => ("crake/log-miss.svg", "crake/log-break.svg"),
        LogKind::System
            if r.dotted.above
                || r.text.contains("disconnected")
                || r.text.contains("lost the gateway") =>
        {
            ("crake/log-miss.svg", "crake/log-break.svg")
        }
        LogKind::Routed if r.why.contains("before the first packet") => {
            ("crake/log-lookup.svg", "crake/log-dns.svg")
        }
        _ => ("crake/log-wire.svg", "crake/log-route.svg"),
    };
    div()
        .relative()
        .flex_none()
        .w(px(180.))
        .h(px(72.))
        .child(layer("crake/log-ground.svg", t.line_strong))
        .child(layer("crake/log-ends.svg", t.ink))
        .child(
            div()
                .absolute()
                .left(px(11.))
                .top(px(30.))
                .w(px(30.))
                .h(px(19.))
                .bg(t.accent_soft),
        )
        .child(layer(wire, t.muted))
        .child(layer(symbol, t.ink))
        .when(r.kind == LogKind::Routed, |d| {
            d.child(layer("crake/log-tick.svg", t.accent))
        })
        .when(r.race.is_some(), |d| {
            d.child(layer("crake/log-race.svg", t.muted))
        })
}

pub(super) fn explanation(r: &Row, picked: Option<jiff::Timestamp>, t: &Theme) -> Div {
    let mut result = div().flex_1().min_w_0();
    if let Some(race) = r.race {
        result = result.child(race::lanes(race, &r.badge, t));
    } else {
        result = result.child(
            div()
                .pt(px(6.))
                .when(r.attempts.is_empty(), |d| d.pb(px(6.)))
                .child(crate::model::machine::said(&r.why, r.machine.as_ref())),
        );
    }
    if !r.attempts.is_empty() {
        let mut times = div()
            .mt(px(8.))
            .line_height(px(21.))
            .flex()
            .flex_col()
            .gap(px(4.));
        let selected = picked.unwrap_or(r.at);
        for (at, time) in std::iter::once((&r.at, &r.time))
            .chain(r.attempts.iter().rev().map(|(at, time)| (at, time)))
        {
            times = times.child(
                div()
                    .flex()
                    .gap(px(12.))
                    .child(
                        div()
                            .font_family(fonts::MONO)
                            .text_size(px(13.))
                            .child(time.clone()),
                    )
                    .child(
                        div()
                            .when(*at == selected, |d| {
                                d.font_weight(FontWeight::SEMIBOLD).text_color(t.accent)
                            })
                            .child("No reply on either path."),
                    ),
            );
        }
        result = result.child(times);
    }
    div()
        .mt(px(4.))
        .pb(px(12.))
        .max_w(px(710.))
        .flex()
        .items_center()
        .gap(px(20.))
        .child(picture(r, t))
        .child(result)
}
