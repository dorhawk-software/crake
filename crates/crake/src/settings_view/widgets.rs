//! The controls Settings' sections share.

use super::*;

/// A setting's name, and what its "?" opened (the row shows it under it).
pub(super) struct Title {
    pub line: Div,
    pub card: Option<Div>,
}

/// Rows on hairlines (tone, not outlines: until 2026-11-30 a bordered card).
pub(super) fn group() -> Div {
    div().mt(px(8.))
}

pub(super) fn sub(text: &str, t: &Theme) -> impl IntoElement {
    div()
        .mt(px(4.))
        .text_size(px(13.))
        .line_height(px(19.))
        .text_color(t.muted)
        .child(crate::said::said(text))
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
                .gap(px(20.))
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

pub(super) fn toggle(id: &'static str, on: bool, t: &Theme) -> Stateful<Div> {
    switch(id.into(), on, t)
}

pub(super) fn switch(id: gpui_kit::ElementId, on: bool, t: &Theme) -> Stateful<Div> {
    use gpui_kit::AnimationExt;
    let (edge, accent, knob) = (t.line_strong, t.accent, t.accent_ink);
    div()
        .id(id)
        .w(px(42.))
        .h(px(24.))
        .flex_none()
        .rounded_full()
        .cursor_pointer()
        .child(div().relative().size_full().rounded_full().with_spring(
            "setting-knob",
            crate::motion::toward(on),
            move |track, phase| {
                track.bg(phase.interpolate(edge, accent)).child(
                    div()
                        .absolute()
                        .top(px(3.))
                        .left(px(3. + 18. * phase.0))
                        .size(px(18.))
                        .rounded_full()
                        .shadow_sm()
                        .bg(phase.interpolate(gpui_kit::rgb(0xFFFFFF), knob)),
                )
            },
        ))
}

/// A menu is at least this wide, and at least as wide as its control: its
/// edges line up with a wider one's.
const MENU_NARROWEST: Pixels = px(180.);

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
            .active(|s| s.bg(t.accent_soft).border_color(t.accent))
            .when_some(this.found, |button, setting| {
                button.when(
                    matches!(
                        (setting, id),
                        (Titled::TwoAnswer, "both")
                            | (Titled::ForgetUnused, "forget")
                            | (Titled::KeepLog, "keep")
                            | (Titled::Appearance, "appearance")
                            | (Titled::RoutesAHost, "notify")
                    ),
                    |b| b.track_focus(&this.target),
                )
            })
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
            .child(div().min_w_0().child(chosen))
            .child(
                svg()
                    .path("crake/chevron-down.svg")
                    .size(px(16.))
                    .flex_none()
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
            .min_w(width.max(MENU_NARROWEST))
            .py(px(4.))
            .bg(t.panel)
            .border_1()
            .border_color(t.line_strong)
            .rounded(px(6.));
        for (i, (value, label)) in options.iter().enumerate() {
            let selected = *value == current;
            let pick = pick.clone();
            let value = (*value).to_owned();
            menu = menu.child(
                div()
                    .id((id, i))
                    .px(px(10.))
                    .py(px(6.))
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .feedback()
                    .fill(if selected { t.accent_soft } else { t.panel }, t.surface)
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
