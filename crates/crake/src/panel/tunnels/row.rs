//! A3.1: the detail link lights the whole row. The switch is a sibling
//! with its own pointer and keyboard target, never inside the link.
use super::*;
use gpui_kit::{AnimationExt as _, App, FocusHandle};

#[derive(IntoElement)]
pub(super) struct TunnelRow {
    pub index: usize,
    pub two_lines: bool,
    pub on: bool,
    pub detail: Stateful<Div>,
    pub toggle: Stateful<Div>,
}

struct Highlight {
    focus: FocusHandle,
    over: bool,
    toggle: bool,
    selected: bool,
    left: Option<Instant>,
}

const LEAVE: Duration = Duration::from_millis(160);

impl Highlight {
    fn wash(
        &mut self,
        i: usize,
        window: &mut Window,
        cx: &App,
        tint: gpui_kit::Rgba,
    ) -> impl IntoElement + use<> {
        let selected =
            self.over || (window.last_input_was_keyboard() && self.focus.is_focused(window));
        if self.selected != selected {
            self.left = (!selected).then(Instant::now);
            self.selected = selected;
        }
        let opacity = self.left.map_or(f32::from(selected), |at| {
            1. - Run::new(at, LEAVE).eased(window, cx)
        });
        div()
            .absolute()
            .inset_0()
            .rounded(px(6.))
            .bg(tint)
            .opacity(opacity)
            .id((
                if selected {
                    "tunnel-wash"
                } else {
                    "tunnel-fade"
                },
                i,
            ))
            .test_support()
    }
}

impl RenderOnce for TunnelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let i = self.index;
        let t = Theme::current(cx);
        let state = window.use_keyed_state(("tray-tunnel", i), cx, |_, cx| Highlight {
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            over: false,
            toggle: false,
            selected: false,
            left: None,
        });
        let wash = state.update(cx, |h, cx| h.wash(i, window, cx, t.accent_soft));
        let h = state.read(cx);
        let over = state.clone();
        let focused = window.last_input_was_keyboard() && h.focus.is_focused(window);
        let detail = self
            .detail
            .track_focus(&h.focus)
            .active(|s| s.top(px(1.)))
            .on_hover(move |inside, _, cx| {
                over.update(cx, |h, cx| {
                    h.over = *inside;
                    cx.notify()
                })
            })
            .children(focused.then(|| focus_ring(t.accent)))
            .child(arrow(i, h.selected, t.accent));
        let toggle = self
            .toggle
            .relative()
            .flex_none()
            .rounded_full()
            .cursor_pointer()
            .w(px(46.))
            .h(px(36.))
            .flex()
            .items_center()
            .children(h.toggle.then(|| outline(i, t.accent)))
            .on_hover(move |inside, _, cx| {
                state.update(cx, |h, cx| {
                    h.toggle = *inside;
                    cx.notify()
                })
            })
            .child(switch(("track", i), self.on, &t));
        div()
            .relative()
            .mx(px(SIDE))
            .px(px(ROW_INSET))
            .py(px(8.))
            .min_h(px(58.))
            // practices-allow pop: fixed spacing between rows, independent of tunnel state
            .when(i > 0, |row| row.mt(px(4.)))
            .flex()
            .gap(px(10.))
            .items_center()
            .when(self.two_lines, |row| row.items_start())
            .child(wash)
            .child(detail.test_support())
            .child(toggle.test_support())
    }
}

fn focus_ring(accent: gpui_kit::Rgba) -> Div {
    div()
        .absolute()
        .inset(px(-4.))
        .rounded(px(10.))
        .border_2()
        .border_color(accent)
}

fn arrow(i: usize, selected: bool, accent: gpui_kit::Rgba) -> impl IntoElement {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .child(
            svg()
                .path("crake/tray-chevron.svg")
                .size(px(12.))
                .text_color(accent),
        )
        .with_spring(
            ("tray-arrow", i),
            crate::motion::toward(selected),
            |arrow, p| arrow.right(p.interpolate(px(3.), px(-1.))).opacity(p.0),
        )
}

fn outline(i: usize, accent: gpui_kit::Rgba) -> impl IntoElement {
    div()
        .absolute()
        .top(px(1.))
        .left(px(-4.))
        .w(px(54.))
        .h(px(34.))
        .rounded_full()
        .border_2()
        .border_color(accent)
        .id(("switch-outline", i))
        .test_support()
}
