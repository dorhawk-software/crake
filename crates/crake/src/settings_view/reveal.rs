//! Fold the measured content without scaling its text or controls.
use super::*;
use std::cell::Cell;

#[derive(gpui_kit::IntoElement)]
pub(super) struct Reveal {
    pub id: gpui_kit::ElementId,
    pub open: bool,
    pub body: Div,
}

impl gpui_kit::RenderOnce for Reveal {
    fn render(self, window: &mut Window, cx: &mut gpui_kit::App) -> impl IntoElement {
        let measurements =
            window.use_keyed_state(self.id, cx, |_, _| (Cell::new(Pixels::ZERO), None));
        let moving = crate::motion::enabled(cx);
        let phase = measurements.update(cx, |(_, state), _| {
            crate::log_view::fold_phase(state, self.open, window, moving)
        });
        if phase == 0. && !self.open {
            return div();
        }
        let height = measurements.read(cx).0.get();
        let frame = div()
            .overflow_hidden()
            .opacity(phase)
            .child(self.body.flex_none())
            .on_children_prepainted(move |children, _, cx| {
                measurements.read(cx).0.set(children[0].size.height);
            });
        if phase == 1. {
            frame
        } else {
            frame.h(height * phase)
        }
    }
}
