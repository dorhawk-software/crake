//! An opened routed row: the race in the sentence's place, one lane for the
//! direct attempt and one for the tunnel (DESIGN.md, "The identity pass").

use std::time::Duration;

use crake_proto::line::{Direct, Race};

use super::*;
use crate::units::{MILLIS_PER_SEC, MILLIS_PER_SEC_F};

/// The two lanes.
pub(super) fn lanes(race: Race, tunnel_name: &str, t: &Theme) -> Div {
    let ended = match race.direct {
        Direct::NoAnswer { waited } => format!("no answer in {}", spelled(waited)),
        Direct::Refused => "refused".to_owned(),
        Direct::Unreachable => "unreachable".to_owned(),
    };
    let names = div()
        .max_w(px(210.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .font_family(fonts::MONO)
        .child("direct")
        .child(format!("through {tunnel_name}"));
    let drawings = div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(miss(race.direct, t.muted))
        .child(
            div()
                .h(px(20.))
                .w(gpui_kit::relative(HIT))
                .flex()
                .items_center()
                .child(div().flex_1().h(px(1.5)).bg(t.muted))
                .child(div().size(px(7.)).rounded(px(3.5)).bg(t.ink)),
        );
    let answered = div()
        .text_color(t.ink)
        .font_weight(FontWeight::SEMIBOLD)
        .child(format!("answered in {}", spelled(race.through)));
    let ends = div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(ended)
        .child(answered);
    div()
        .w_full()
        .flex()
        .gap(px(12.))
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(t.ink)
        .child(names)
        .child(drawings)
        .child(ends)
}

const HIT: f32 = 0.42;
const REFUSAL: f32 = 0.36;

fn miss(direct: Direct, ink: gpui_kit::Rgba) -> Div {
    let dotted = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let y = bounds.center().y;
            let mut line = PathBuilder::stroke(px(1.5)).dash_array(&[px(2.), px(3.)]);
            line.move_to(point(bounds.left(), y));
            line.line_to(point(bounds.right(), y));
            if let Ok(path) = line.build() {
                window.paint_path(path, ink);
            }
        },
    )
    .flex_1()
    .h_full();
    div()
        .h(px(20.))
        .w_full()
        .when(!matches!(direct, Direct::NoAnswer { .. }), |d| {
            d.w(gpui_kit::relative(REFUSAL))
        })
        .flex()
        .items_center()
        .gap(px(4.))
        .child(dotted)
        .child(
            svg()
                .path("crake/log-cross.svg")
                .size(px(12.))
                .text_color(ink),
        )
}

/// "38 ms", "3 s", "1.5 s"; an answer within a millisecond took one.
pub(crate) fn spelled(took: Duration) -> String {
    let ms = (took.as_millis() as u64).max(1);
    if ms < MILLIS_PER_SEC {
        return format!("{ms}\u{a0}ms");
    }
    if ms.is_multiple_of(MILLIS_PER_SEC) {
        return format!("{}\u{a0}s", ms / MILLIS_PER_SEC);
    }
    format!("{:.1}\u{a0}s", ms as f64 / MILLIS_PER_SEC_F)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_reads_in_its_own_unit() {
        assert_eq!(spelled(Duration::from_micros(300)), "1\u{a0}ms");
        assert_eq!(spelled(Duration::from_millis(38)), "38\u{a0}ms");
        assert_eq!(spelled(Duration::from_millis(400)), "400\u{a0}ms");
        assert_eq!(spelled(Duration::from_secs(3)), "3\u{a0}s");
        assert_eq!(spelled(Duration::from_millis(1512)), "1.5\u{a0}s");
    }
}
