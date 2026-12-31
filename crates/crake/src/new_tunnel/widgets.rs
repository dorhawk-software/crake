//! The controls New tunnel's steps share.

use super::*;
use crate::motion::HoverExt as _;

impl NewTunnel {
    /// A drop-down like the design's `<select>`.
    #[allow(clippy::too_many_arguments)] // one control's whole description
    pub(super) fn dropdown(
        &self,
        id: &'static str,
        options: Vec<(String, String)>,
        current: String,
        width: Option<Pixels>,
        t: &Theme,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, String, &mut Context<Self>) + Clone + 'static,
    ) -> Div {
        let chosen = options
            .iter()
            .find(|(v, _)| *v == current)
            .map_or(current.clone(), |(_, l)| l.clone());
        let open = self.open_select == Some(id);
        let mut picker = div().relative().child(
            div()
                .id(id)
                .when_some(width, |d, w| d.w(w))
                .when(width.is_none(), |d| d.w_full())
                .h(px(40.))
                .pl(px(12.))
                .pr(px(10.))
                .flex()
                .items_center()
                .justify_between()
                .border_1()
                .border_color(t.line_strong)
                .rounded(px(6.))
                .bg(t.panel)
                .cursor_pointer()
                .gap(px(12.))
                .child(div().flex_1().min_w_0().truncate().child(chosen))
                .child(
                    svg()
                        .path("crake/chevron-down.svg")
                        .size(px(16.))
                        .text_color(t.muted),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_select = if open { None } else { Some(id) };
                    // One list open at a time, each from its top.
                    this.menu_scroll.set_offset(gpui_kit::point(px(0.), px(0.)));
                    cx.notify();
                }))
                .test_support(),
        );
        if open {
            // practices-allow types: GPUI element ID supplied by the dropdown caller
            let group = id == "group";
            // A long list (a gateway's groups, OpenVPN 3's profiles)
            // scrolls rather than running past the window's edge.
            let mut menu = div()
                .id((id, usize::MAX))
                // practices-allow pop: each dropdown has a fixed amount of space below it
                .max_h(if group { px(132.) } else { px(MENU_TALLEST) })
                .overflow_y_scroll()
                .track_scroll(&self.menu_scroll)
                .py(px(4.));
            for (i, (value, label)) in options.into_iter().enumerate() {
                let selected = value == current;
                let pick = pick.clone();
                menu = menu.child(
                    div()
                        .id((id, i))
                        .px(px(12.))
                        .py(px(8.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .whitespace_nowrap()
                        .cursor_pointer()
                        .feedback()
                        .fill(t.panel, t.surface)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .when(selected, |d| d.font_weight(FontWeight::SEMIBOLD))
                                .child(label),
                        )
                        .when(selected, |d| {
                            d.child(
                                svg()
                                    .path("crake/check.svg")
                                    .size(px(16.))
                                    .text_color(t.accent),
                            )
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_select = None;
                            pick(this, value.clone(), cx);
                            cx.notify();
                        }))
                        .test_support(),
                );
            }
            // Its scrollbar over the list, on a frame that holds still.
            let menu = crate::controls::over_shown(menu, &self.menu_scroll)
                .absolute()
                // practices-allow pop: placement is constant for each dropdown
                .top(if group { px(0.) } else { px(44.) })
                .left_0()
                .min_w(width.unwrap_or(px(180.)).max(px(180.)))
                .when(width.is_none(), |menu| menu.right_0())
                .bg(t.panel)
                .border_1()
                .border_color(t.line_strong)
                .rounded(px(6.))
                // practices-allow clip: the list scrolls under it; its rows start 4 px in, past the corners
                .overflow_hidden();
            picker = picker.child(gpui_kit::deferred(menu.occlude()).with_priority(1));
        }
        picker
    }
}

/// A dropdown's tallest: about seven rows.
const MENU_TALLEST: f32 = 240.;

pub(super) fn heading(text: &'static str) -> impl IntoElement {
    div()
        .text_size(px(22.))
        .line_height(px(28.))
        .font_weight(FontWeight::BOLD)
        .child(text)
}

pub(super) fn label(text: impl Into<gpui_kit::SharedString>) -> impl IntoElement {
    div()
        .mb(px(6.))
        .line_height(px(19.))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

/// A 40 px text field.
pub(super) fn field(input: &Entity<InputState>, mono: bool, t: &Theme) -> Div {
    div()
        .h(px(40.))
        .text_size(px(14.))
        // The input pads itself; together they make the design's 12 px.
        .px(px(2.))
        .flex()
        .items_center()
        .border_1()
        .border_color(t.line_strong)
        .rounded(px(6.))
        .bg(t.panel)
        .when(mono, |d| d.font_family(fonts::MONO))
        .child(
            Input::new(input)
                .appearance(false)
                .when(mono, |i| i.text_size(px(13.))),
        )
}

pub(super) fn radio(selected: bool, t: &Theme) -> impl IntoElement {
    div()
        .size(px(18.))
        .flex_none()
        .rounded_full()
        .border(px(1.6))
        .border_color(if selected { t.accent } else { t.muted })
        .flex()
        .items_center()
        .justify_center()
        .when(selected, |d| {
            d.child(div().size(px(7.2)).rounded_full().bg(t.accent))
        })
}

/// A step's choices: one block of rows, 2 px between them, rounded where
/// the block's own corners are (the user, 2026-11-30).
pub(super) fn block() -> Div {
    div().flex().flex_col().gap(px(2.))
}

/// Which of its block's corners a row lies in: it rounds those itself,
/// since GPUI clips children square.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    Top,
    Middle,
    Bottom,
    /// The block's only row: all four corners.
    Only,
}

impl Place {
    /// The row at `i` of `count` (a block has two rows or more).
    pub(super) fn of(i: usize, count: usize) -> Self {
        match i {
            0 => Self::Top,
            _ if i + 1 == count => Self::Bottom,
            _ => Self::Middle,
        }
    }

    pub(super) fn round<E: gpui_kit::Styled>(self, row: E) -> E {
        match self {
            Self::Top => row.rounded_t(px(8.)),
            Self::Middle => row,
            Self::Bottom => row.rounded_b(px(8.)),
            Self::Only => row.rounded(px(8.)),
        }
    }
}

/// A choice as a block's row: radio, name (and tag), explanation; the
/// chosen one on the accent's tint.
pub(super) fn choice(
    id: impl Into<gpui_kit::ElementId>,
    selected: bool,
    place: Place,
    name: &'static str,
    sub: impl Into<gpui_kit::SharedString>,
    tag: Option<&'static str>,
    t: &Theme,
) -> Stateful<Div> {
    place.round(
        div()
            .id(id)
            .py(px(11.))
            .px(px(14.))
            .flex()
            .items_center()
            .gap(px(12.))
            .bg(if selected { t.accent_soft } else { t.surface })
            .cursor_pointer()
            .child(radio(selected, t))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(8.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(name)
                            .when_some(tag, |d, tag| {
                                d.child(div().text_size(px(12.)).text_color(t.accent).child(tag))
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(px(19.))
                            .text_color(t.muted)
                            .child(sub.into()),
                    ),
            ),
    )
}

/// The row that opens what is folded away (the protocols, Advanced), and
/// how much there is.
pub(super) fn fold(
    id: &'static str,
    open: bool,
    text: &'static str,
    count: String,
    t: &Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(44.))
        .pl(px(17.))
        .pr(px(14.))
        .flex()
        .items_center()
        .gap(px(12.))
        .bg(t.surface)
        .cursor_pointer()
        .child(crate::motion::chevron(
            open,
            crate::motion::Closed::Down,
            t.muted,
        ))
        .child(div().flex_1().child(text))
        .child(div().text_size(px(13.)).text_color(t.muted).child(count))
}

/// A quiet box, words only: "Back", "Choose a file…".
pub(super) fn quiet(
    id: impl Into<gpui_kit::ElementId>,
    text: impl Into<gpui_kit::SharedString>,
    height: Pixels,
    t: &Theme,
) -> crate::motion::Hover {
    div()
        .id(id)
        .flex_none()
        .h(height)
        .px(px(12.))
        .flex()
        .items_center()
        .border_1()
        .border_color(t.line_strong)
        .rounded(px(6.))
        .bg(t.panel)
        .text_color(t.ink)
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .cursor_pointer()
        .feedback()
        .fill(t.panel, t.surface)
        .child(text.into())
}

/// A checkbox with its label.
pub(super) fn checkbox(
    id: &'static str,
    on: bool,
    text: &'static str,
    t: &Theme,
    toggle: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .child(crate::controls::tick_box(
            on,
            div()
                .size(px(18.))
                .flex_none()
                .rounded(px(4.))
                .border(px(1.5))
                .flex()
                .items_center()
                .justify_center(),
            svg()
                .path("crake/check.svg")
                .size(px(12.))
                .text_color(t.accent_ink),
            t,
        ))
        .child(text)
        .on_click(toggle)
}

/// A command to copy, with Copy joined on (DESIGN.md, Small actions and
/// links): `button` from `copy_button`, its click the caller's.
// practices-allow types: a command, as the person types it in a terminal
pub(super) fn copy_line(command: &str, button: impl IntoElement, surface: gpui_kit::Rgba) -> Div {
    div()
        .mt(px(8.))
        .flex()
        .items_stretch()
        .rounded(px(6.))
        .bg(surface)
        // practices-allow clip: a long command stays inside; no child paints a corner
        .overflow_hidden()
        .text_size(px(13.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .px(px(12.))
                .py(px(8.))
                .font_family(fonts::MONO)
                .child(command.to_owned()),
        )
        .child(button)
}

/// Copy, or Copied for a moment after.
pub(super) fn copy_button(
    id: impl Into<gpui_kit::ElementId>,
    copied: bool,
    t: &Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(12.))
        .border_l_1()
        .border_color(t.line)
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .child(crate::controls::copy_word(copied, t))
}

/// Copied stays for a moment, then turns back into Copy.
pub(super) fn show_copied_until_it_fades(cx: &mut Context<NewTunnel>) {
    cx.notify();
    cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(super::ipsec::COPIED_FOR)
            .await;
        let _ = this.update(cx, |_, cx| cx.notify());
    })
    .detach();
}
