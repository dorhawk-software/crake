//! An opened routed row: the race in the sentence's place, one lane for the
//! direct attempt and one for the tunnel (DESIGN.md, "The identity pass").

use std::time::Duration;

use crake_proto::line::{Direct, Race};

use super::*;
use crate::units::{MILLIS_PER_SEC, MILLIS_PER_SEC_F};

/// The two lanes.
pub(super) fn lanes(race: Race, tunnel_name: &str, t: &Theme) -> Div {
    let (path, ended) = match race.direct {
        Direct::NoAnswer { waited } => (
            "crake/lane-waiting.svg",
            format!("no answer in {}", spelled(waited)),
        ),
        Direct::Refused => ("crake/lane-refused.svg", "refused".to_owned()),
        Direct::Unreachable => ("crake/lane-refused.svg", "unreachable".to_owned()),
    };
    let names = div()
        .flex_none()
        .font_family(fonts::MONO)
        .child("direct")
        .child(format!("through {tunnel_name}"));
    let drawings = div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .child(lane(path, t.muted))
        .child(lane("crake/lane-answered.svg", t.muted).child(end_dot(t.ink)));
    let answered = div()
        .text_color(t.ink)
        .font_weight(FontWeight::SEMIBOLD)
        .child(format!("answered in {}", spelled(race.through)));
    let ends = div().flex_none().child(ended).child(answered);
    let all = div()
        .min_w(px(LANES_WIDTH))
        .flex()
        .gap(px(10.))
        .text_size(px(12.))
        .line_height(px(LANE_LINE))
        .text_color(t.muted)
        .child(names)
        .child(drawings)
        .child(ends);
    div().mt(px(6.)).flex().child(all)
}

/// Both lanes with their words: the drawings are centred in what the words
/// leave, so the ends line up from row to row.
const LANES_WIDTH: f32 = 420.;
/// A lane's height with the gap under it, and its drawing's own size.
const LANE_LINE: f32 = 22.;
const LANE_WIDTH: f32 = 160.;
const LANE_HEIGHT: f32 = 12.;
/// Where the answer's dot is in its lane, and its size.
const DOT_X: f32 = 33.4;
const DOT: f32 = 7.2;

fn lane(path: &'static str, ink: gpui_kit::Rgba) -> Div {
    let drawn = svg()
        .path(path)
        .w(px(LANE_WIDTH))
        .h(px(LANE_HEIGHT))
        .text_color(ink);
    div()
        .relative()
        .w(px(LANE_WIDTH))
        .flex_none()
        .h(px(LANE_LINE))
        .flex()
        .items_center()
        .child(drawn)
}

fn end_dot(ink: gpui_kit::Rgba) -> Div {
    div()
        .absolute()
        .left(px(DOT_X))
        .top(px((LANE_LINE - DOT) / 2.))
        .size(px(DOT))
        .rounded(px(DOT / 2.))
        .bg(ink)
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
