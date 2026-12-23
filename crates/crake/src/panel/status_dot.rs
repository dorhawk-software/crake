//! The dot by "Crake" in the panel's header: what Crake is doing, in one
//! colour; no breathing, no pulse (the user, milestone 7c).

use gpui_kit::prelude::*;
use gpui_kit::{Div, div, px};

use crate::model::Model;
use crate::theme::Theme;
use crate::tray::{Badge, Shape};

/// What it says, red before the rest: what the bird in the tray says
/// (design/proposals/audit-2026-10-17.html, 6).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dot {
    /// Nothing to listen for.
    Off,
    Listening,
    Trouble,
}

impl Dot {
    const ALL: [Self; 3] = [Self::Off, Self::Listening, Self::Trouble];

    fn of(model: &Model) -> Self {
        if model.tunnels.iter().any(crate::model::reconnecting) {
            return Self::Trouble;
        }
        match model.shape().badged() {
            (_, Some(Badge::Trouble)) => Self::Trouble,
            (Shape::Listening | Shape::Routed, _) => Self::Listening,
            _ => Self::Off,
        }
    }
}

/// All three lie on one spot, and the one that's true fades in as the one
/// before it fades out.
pub(super) fn drawn(model: &Model, t: &Theme) -> Div {
    let now = Dot::of(model);
    let mut spot = div().relative().size(px(8.));
    for dot in Dot::ALL {
        let color = match dot {
            Dot::Off => t.line_strong,
            Dot::Listening => t.accent,
            Dot::Trouble => t.danger,
        };
        spot = spot.child(div().absolute().inset_0().child(crate::motion::comes(
            ("dot", dot as usize),
            dot == now,
            div().size(px(8.)).rounded_full().bg(color),
        )));
    }
    spot
}
