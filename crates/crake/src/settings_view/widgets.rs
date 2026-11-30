//! The controls Settings' sections share.

use super::*;

/// A setting's name, and what its "?" opened (the row shows it under it).
pub(super) struct Title {
    pub line: Div,
    pub card: Option<Div>,
}

/// Rows on hairlines (tone, not outlines: until 2026-11-30 a bordered card).
pub(super) fn group() -> Div {
    div().mt(px(12.))
}

pub(super) fn sub(text: &str, t: &Theme) -> impl IntoElement {
    div()
        .mt(px(2.))
        .text_size(px(13.))
        .line_height(px(19.))
        .text_color(t.muted)
        .child(text.to_owned())
}

/// A setting: its label and explanation on the left, the control on the
/// right, what its "?" opened under both.
pub(super) fn row(
    title: Title,
    explain: Option<&str>,
    control: impl IntoElement,
    divided: bool,
    t: &Theme,
) -> impl IntoElement {
    div()
        .py(px(16.))
        .when(divided, |r| r.border_t_1().border_color(t.line))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(16.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(title.line)
                        .when_some(explain, |c, e| c.child(sub(e, t))),
                )
                .child(div().flex_none().child(control)),
        )
        .children(title.card)
}

/// A setting with something to do under its explanation (`no_tray_view`):
/// the control at the title's height, the thing below across the row.
pub(super) fn row_below(
    title: Title,
    explain: &str,
    control: impl IntoElement,
    below: Option<AnyElement>,
    t: &Theme,
) -> impl IntoElement {
    div()
        .py(px(16.))
        .border_t_1()
        .border_color(t.line)
        .child(
            div()
                .flex()
                // Level with the title once something hangs below.
                .map(|r| match below {
                    Some(_) => r.items_start(),
                    None => r.items_center(),
                })
                .gap(px(16.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(title.line)
                        .child(sub(explain, t)),
                )
                .child(div().flex_none().child(control)),
        )
        .children(title.card)
        .when_some(below, |r, b| r.child(div().mt(px(10.)).flex().child(b)))
}

/// A question asked where it was raised (DESIGN.md, "Asked in place"): a
/// tinted block a little wider than the rows, over the row that asked.
pub(super) fn asked(t: &Theme) -> Div {
    div()
        .mx(px(-16.))
        .my(px(10.))
        .py(px(14.))
        .px(px(16.))
        .rounded(px(8.))
        .bg(t.surface)
}

pub(super) fn toggle(id: &'static str, on: bool, t: &Theme) -> Stateful<Div> {
    crate::panel::switch(id, on, t)
}

/// A quiet box (Edit, Remove…, Clear log…): words only. `armed`: the colour
/// it takes when pointed at (a destructive action is quiet until then;
/// design/proposals/audit-2026-10-17.html, 2).
pub(super) fn small_button(
    id: impl Into<gpui_kit::ElementId>,
    label: &'static str,
    ink: gpui_kit::Rgba,
    armed: Option<gpui_kit::Rgba>,
    t: &Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .when_some(armed, |b, c| {
            b.hover(move |b| b.border_color(c).text_color(c))
        })
        .h(px(34.))
        .px(px(12.))
        .flex()
        .items_center()
        .border_1()
        .border_color(t.line)
        .rounded(px(6.))
        .bg(t.panel)
        .text_color(ink)
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .cursor_pointer()
        .on_mouse_down(gpui_kit::MouseButton::Left, |_, _, cx| {
            cx.stop_propagation()
        })
        .child(label)
}

/// A drop-down like the design's `<select>`: 34 px, its options below.
#[allow(clippy::too_many_arguments)] // one control's whole description
pub(super) fn select(
    this: &Settings,
    id: &'static str,
    width: Pixels,
    options: &[(&'static str, &'static str)],
    current: &str,
    t: &Theme,
    cx: &mut Context<Settings>,
    pick: impl Fn(&mut Settings, String, &mut Context<Settings>) + Clone + 'static,
) -> Div {
    let chosen = options
        .iter()
        .find(|(v, _)| *v == current)
        .map_or(current.to_owned(), |(_, l)| (*l).to_owned());
    let open = this.open_select == Some(id);
    let mut picker = div().relative().child(
        div()
            .id(id)
            .w(width)
            .h(px(34.))
            .px(px(10.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.))
            .border_1()
            .border_color(t.line_strong)
            .rounded(px(6.))
            .bg(t.panel)
            .text_size(px(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .child(chosen)
            .child(
                svg()
                    .path("crake/chevron-down.svg")
                    .size(px(12.))
                    .text_color(t.muted),
            )
            .keys()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_select = if open { None } else { Some(id) };
                cx.notify();
            }))
            .test_support(),
    );
    if open {
        let mut menu = div()
            .absolute()
            .top(px(38.))
            .right_0()
            .min_w(px(180.))
            .py(px(4.))
            .bg(t.panel)
            .border_1()
            .border_color(t.line_strong)
            .rounded(px(6.));
        for (i, (value, label)) in options.iter().enumerate() {
            let on = *value == current;
            let pick = pick.clone();
            let value = (*value).to_owned();
            menu = menu.child(
                div()
                    .id((id, i))
                    .px(px(10.))
                    .py(px(6.))
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .when(on, |b| b.bg(t.accent_soft))
                    .hover(|s| s.bg(t.surface))
                    .child(*label)
                    .keys()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_select = None;
                        pick(this, value.clone(), cx);
                        cx.notify();
                    }))
                    .test_support(),
            );
        }
        picker = picker.child(gpui_kit::deferred(menu.occlude()).with_priority(1));
    }
    picker
}
