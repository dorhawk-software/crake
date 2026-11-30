//! The log's rows: one decision or event each, with its reason and time.
//! A routed row, pointed at or reached with the keyboard, shows "Show in
//! ACME" in its badge's place (design/screens/log.html?pointed=13:21).

use super::*;

impl Log {
    /// A day's rows: time, mark, the sentence and its reason, the tunnel.
    pub(super) fn rows(
        &mut self,
        day: &str,
        rows: Vec<Row>,
        empty: &'static str,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut list = div().px(px(LIST_INSET));
        if rows.is_empty() && !empty.is_empty() {
            return list.child(
                div()
                    .py(px(20.))
                    .border_t_1()
                    .border_color(t.line)
                    .text_color(t.muted)
                    .child(empty),
            );
        }
        let last = rows.len().saturating_sub(1);
        for (i, r) in rows.into_iter().enumerate() {
            let last = i == last;
            let routed = r.show_in.clone().map(|(tunnel, host)| {
                let key = key(day, &r);
                let focus = self
                    .row_focus
                    .entry(key.clone())
                    .or_insert_with(|| cx.focus_handle())
                    .clone();
                let lit = self.pointed.as_deref() == Some(key.as_str()) || focus.is_focused(window);
                Routed {
                    key,
                    focus,
                    lit,
                    tunnel,
                    host,
                }
            });
            let uses = r
                .question
                .as_ref()
                .filter(|q| !q.choices.is_empty())
                .map(|q| uses(&key(day, &r), q, t, cx));
            list = list.child(match routed {
                Some(routed) => self.routed_row(r, routed, last, t, cx),
                None => row(r, None, uses.map(IntoElement::into_any_element), last, t)
                    .into_any_element(),
            });
        }
        list
    }

    /// A routed row: the pointer over it, or the keyboard on it, tints it to
    /// the window's edges and puts "Show in ACME" where its badge was. The
    /// badge is the row's tab stop, so the keyboard finds it too.
    fn routed_row(
        &mut self,
        r: Row,
        routed: Routed,
        last: bool,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Routed {
            key,
            focus,
            lit,
            tunnel,
            host,
        } = routed;
        let stop = if lit {
            crate::controls::action(
                gpui_kit::SharedString::from(format!("show-in:{key}")),
                format!("Show in {}", r.badge),
                t,
            )
            .flex_none()
        } else {
            badge(r.badge.clone(), t).id(gpui_kit::SharedString::from(format!("show-in:{key}")))
        }
        .track_focus(&focus)
        .keys()
        .on_click(cx.listener(move |_, _, _, cx| {
            cx.emit(ShowIn(tunnel.clone(), host.clone()));
        }))
        .test_support()
        .into_any_element();
        let pointed = key.clone();
        let nav_hover = t.nav_hover;
        row(r, Some(stop), None, last, t)
            .id(gpui_kit::SharedString::from(format!("row:{key}")))
            .when(lit, |row| {
                // The tint runs under the list's inset to the window's edges;
                // the hairline above stays the list's width.
                row.bg(nav_hover).shadow(vec![
                    edge(nav_hover, -LIST_INSET),
                    edge(nav_hover, LIST_INSET),
                ])
            })
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if *hovered {
                    this.pointed = Some(pointed.clone());
                } else if this.pointed.as_deref() == Some(pointed.as_str()) {
                    this.pointed = None;
                }
                cx.notify();
            }))
            .into_any_element()
    }
}

/// A routed row's tunnel and host, and whether it's lit (pointed at, or
/// the keyboard on it).
struct Routed {
    key: String,
    focus: FocusHandle,
    lit: bool,
    tunnel: String,
    host: String,
}

/// The rows' inset from the window's edges (px).
const LIST_INSET: f32 = 20.;

/// A row's key, kept while new rows come in above it.
fn key(day: &str, r: &Row) -> String {
    format!("{day}|{}|{}", r.time, r.text)
}

/// The tint's copy beside the row, `dx` px across.
fn edge(color: gpui_kit::Rgba, dx: f32) -> gpui_kit::BoxShadow {
    gpui_kit::BoxShadow {
        color: color.into(),
        offset: gpui_kit::point(px(dx), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(0.),
        inset: false,
    }
}

/// A short name's question's "Use ACME's", one for each tunnel still up
/// that knows it, under its reason: as the panel's row has them, while it
/// can still be answered (waiting-for-you.html). Drawn over the row's
/// reason.
fn uses(
    row: &str,
    q: &crate::model::Question,
    t: &Theme,
    cx: &mut Context<Log>,
) -> impl IntoElement + use<> {
    let mut actions = div().flex().flex_wrap().gap(px(16.)).mt(px(6.));
    for (tunnel, display, full) in &q.choices {
        let request = crate::Request::UseShortName(tunnel.clone(), q.name.clone(), full.clone());
        actions = actions.child(
            crate::controls::action(
                gpui_kit::SharedString::from(format!("use-short:{row}:{tunnel}")),
                format!("Use {}", crate::model::waiting::possessive(display)),
                t,
            )
            .keys()
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(Asks(request.clone()))))
            .test_support(),
        );
    }
    actions
}

/// One row; `stop` takes the badge's place (a routed row's badge or "Show
/// in"); `under`: what goes under its reason (a question's Use actions).
/// The day's last row lets the line fade under it.
pub(super) fn row(
    r: Row,
    stop: Option<AnyElement>,
    under: Option<AnyElement>,
    last: bool,
    t: &Theme,
) -> Div {
    // What happened, drawn on the day's line (DESIGN.md, "The identity
    // pass"): a routed host branches off with the tick, one left alone is
    // a bar across, an undone one returns, a tunnel's own event is a dot.
    // A question is a sign beside the line.
    let (mark, color, on_line) = match r.kind {
        LogKind::Routed => ("crake/line-routed.svg", t.accent, true),
        LogKind::LeftAlone => ("crake/line-left-alone.svg", t.muted, true),
        LogKind::Undone => ("crake/line-undone.svg", t.muted, true),
        LogKind::System => ("crake/line-dot.svg", t.ink, true),
        // A short name's question needs you while its notice shows;
        // nothing was decided, so it's never teal (waiting-for-you.html).
        LogKind::Asked => match &r.question {
            Some(q) if q.waiting => ("crake/help.svg", t.warning, false),
            Some(_) => ("crake/help.svg", t.muted, false),
            None => ("crake/help.svg", t.accent, false),
        },
    };
    let mark = if on_line {
        svg()
            .path(mark)
            .absolute()
            .left(px(TIME))
            .top(px(MARK_TOP))
            .w(px(GUTTER))
            .h(px(MARK))
            .text_color(color)
    } else {
        svg()
            .path(mark)
            .absolute()
            .left(px(TIME + SIGN_X))
            .top(px(MARK_TOP + 1.))
            .size(px(18.))
            .text_color(color)
    };
    let line = div().absolute().left(px(TIME + LINE_X)).top_0().w(px(LINE));
    let line = if last {
        line.h(px(LINE_FADES)).bg(gpui_kit::linear_gradient(
            DOWN,
            gpui_kit::linear_color_stop(t.line_strong, 0.),
            // To the line's own colour, clear: to clear black it
            // ended in a dark tail on a dark panel (2026-11-30).
            gpui_kit::linear_color_stop(
                gpui_kit::Rgba {
                    a: 0.,
                    ..t.line_strong
                },
                1.,
            ),
        ))
    } else {
        line.bottom_0().bg(t.line_strong)
    };
    let row = div()
        .relative()
        .flex()
        .items_start()
        .child(line)
        .child(mark)
        .child(
            div()
                .w(px(TIME + GUTTER))
                .flex_none()
                .pt(px(12.))
                .font_family(fonts::MONO)
                .text_size(px(13.))
                .text_color(t.muted)
                .child(r.time),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .pt(px(10.))
                .pb(px(12.))
                .text_size(px(14.))
                .line_height(px(20.))
                .child(crate::theme::breakable(&r.text))
                .child(
                    div()
                        .mt(px(1.))
                        .text_size(px(13.))
                        .line_height(px(19.))
                        .text_color(t.muted)
                        .child(crate::theme::breakable(&r.why)),
                )
                .children(under),
        );
    let end = |e: AnyElement| div().flex_none().pt(px(11.)).pl(px(16.)).child(e);
    if let Some(stop) = stop {
        return row.child(end(stop));
    }
    // A question about two tunnels' names: both tunnels' chips.
    if let Some(q) = r.question.filter(|q| !q.tags.is_empty()) {
        return row.child(end(div()
            .flex()
            .gap(px(6.))
            .children(q.tags.into_iter().map(|tag| badge(tag, t)))
            .into_any_element()));
    }
    // A host left alone has no chip: a badge holding a dash said nothing.
    row.when(r.badge != "\u{2014}", |row| {
        row.child(end(badge(r.badge, t).into_any_element()))
    })
}

/// The time's column, and the gutter beside it where the line and what
/// leaves it are drawn (the panel's, panel/decisions.rs).
const TIME: f32 = 56.;
const GUTTER: f32 = 46.;
/// The line: its left edge in the gutter and its weight.
const LINE_X: f32 = 12.;
const LINE: f32 = 1.5;
/// How far the line runs under a day's last row before it has faded, and
/// a gradient's angle that runs top to bottom.
const LINE_FADES: f32 = 56.;
const DOWN: f32 = 180.;
/// A drawing on the line: its height, and how far under the row's top.
const MARK: f32 = 20.;
const MARK_TOP: f32 = 10.;
/// Where a sign that isn't on the line sits (the question).
const SIGN_X: f32 = 20.;

/// The tunnel's badge at a row's end.
fn badge(text: String, t: &Theme) -> Div {
    div()
        .flex_none()
        .px(px(8.))
        .py(px(2.))
        .rounded(px(4.))
        .bg(t.surface)
        .text_color(t.muted)
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}
