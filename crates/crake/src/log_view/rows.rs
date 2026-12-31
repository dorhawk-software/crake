//! The log's rows: one decision or event each, with its reason and time.
//! A routed row, pointed at or reached with the keyboard, shows "Show in
//! ACME" in its badge's place (design/screens/log.html?pointed=13:21); a
//! press on one that was raced opens the race (`race`).

use super::line::TIME;
use super::*;

struct Edges {
    first: bool,
    last: bool,
}
/// An outgoing list has no focus handles, buttons, hover or click listeners.
#[derive(Default)]
pub(super) struct Outgoing {
    pub entries: Vec<Row>,
    pub expanded: Option<jiff::Timestamp>,
}

impl Outgoing {
    pub(super) fn paint(&self, t: &Theme) -> Div {
        let mut list = div()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .px(px(LIST_INSET + ROW_INSET))
            .pt(px(8.));
        for (i, r) in self.entries.iter().enumerate() {
            let edges = Edges {
                first: i == 0,
                last: i + 1 == self.entries.len(),
            };
            let story =
                (Some(r.at) == self.expanded).then(|| story::explanation(r, self.expanded, t));
            list = list.child(row(r.clone(), story, None, None, edges, t, None));
        }
        list
    }
}
struct Toggle<'a, 'b> {
    key: RowKey,
    focus: FocusHandle,
    cx: &'a Context<'b, Log>,
}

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
        let mut list = div().px(px(LIST_INSET)).pt(px(8.)).pb(px(12.));
        if rows.is_empty() {
            return list.child(if self.filtering(cx) {
                nothing(day, t, cx)
            } else {
                div().py(px(20.)).text_color(t.muted).child(empty)
            });
        }
        let last = rows.len() - 1;
        for (i, r) in rows.into_iter().enumerate() {
            let last = Edges {
                first: i == 0,
                last: i == last,
            };
            let key = RowKey::of(day, &r);
            let focus = self
                .summaries
                .entry(key.clone())
                .or_insert_with(|| cx.focus_handle())
                .clone();
            let routed = r
                .show_in
                .clone()
                .map(|target| self.route(key.clone(), target, window, cx));
            let selected = self.is_destination(&r);
            let lit = self.lit(&key, routed.as_ref()) || focus.is_focused(window);
            let content = match routed {
                Some(routed) => self.routed_row(r, routed, last, t, cx),
                None => self.other_row(r, (key.clone(), last), t, cx),
            };
            let linked = self.linked.contains(&key.at);
            let opacity = self.motion.tint(&key, lit || linked, window, cx);
            let touch = key.clone();
            let frame = self.fold_frame(key, window, cx).child(
                div()
                    .relative()
                    .id(gpui_kit::SharedString::from(format!("entry:{touch}")))
                    .on_hover(
                        cx.listener(move |this, over: &bool, _, cx| this.point(&touch, *over, cx)),
                    )
                    .child(tint(if linked { t.accent_soft } else { t.nav_hover }).opacity(opacity))
                    .child(content),
            );
            list =
                list.child(self.destination_row(frame.into_any_element(), selected, t.accent_soft));
        }
        list
    }

    fn route(
        &mut self,
        key: RowKey,
        (tunnel, host): (String, String),
        window: &Window,
        cx: &Context<Self>,
    ) -> Routed {
        let focus = self
            .row_focus
            .entry(key.clone())
            .or_insert_with(|| cx.focus_handle())
            .clone();
        let open = self.opened.contains(&key);
        let lit = open
            || self.pointed.as_ref() == Some(&key)
            || focus.is_focused(window)
            || self.summaries[&key].is_focused(window);
        Routed {
            open,
            key,
            focus,
            lit,
            tunnel,
            host,
        }
    }

    fn is_destination(&self, r: &Row) -> bool {
        self.destination == Some(r.at)
            || r.attempts
                .iter()
                .any(|(at, _)| Some(*at) == self.destination)
    }

    fn lit(&self, key: &RowKey, routed: Option<&Routed>) -> bool {
        routed.is_some_and(|route| route.lit)
            || self.opened.contains(key)
            || self.pointed.as_ref() == Some(key)
    }

    fn fold_frame(&mut self, key: RowKey, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let previous = self.measured.get(&key).copied();
        let height = previous.map(|h| self.motion.height(&key, h, window, cx));
        let handle = cx.weak_entity();
        div()
            .px(px(ROW_INSET))
            .when_some(height, |frame, h| frame.h(h).overflow_y_hidden())
            .on_children_prepainted(move |children, window, _| {
                let h = children[0].size.height;
                if previous == Some(h) {
                    return;
                }
                let key = key.clone();
                let handle = handle.clone();
                window.on_next_frame(move |_, cx| {
                    let _ = handle.update(cx, |this, cx| {
                        if this.measured.insert(key, h) != Some(h) {
                            cx.notify();
                        }
                    });
                });
            })
    }

    fn other_row(
        &self,
        r: Row,
        (key, last): (RowKey, Edges),
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let Some(q) = &r.question {
            let actions = (!q.choices.is_empty()).then(|| uses(&key, q, t, cx).into_any_element());
            return row(r, None, None, actions, last, t, None).into_any_element();
        }
        let selected = self.opened.contains(&key);
        let story = selected.then(|| story::explanation(&r, self.destination, t));
        row(
            r,
            story,
            None,
            None,
            last,
            t,
            Some(Toggle {
                focus: self.summaries[&key].clone(),
                key,
                cx,
            }),
        )
        .into_any_element()
    }

    fn destination_row(
        &mut self,
        content: AnyElement,
        selected: bool,
        tint: gpui_kit::Rgba,
    ) -> AnyElement {
        if !selected {
            return content;
        }
        let scroll = self.days_scroll.clone();
        let jump = std::mem::take(&mut self.jump);
        div()
            .id("log-destination")
            .bg(tint)
            .child(
                div()
                    .on_children_prepainted(move |children, window, _| {
                        if jump {
                            let top = children[0].top();
                            let scroll = scroll.clone();
                            window.on_next_frame(move |window, _| {
                                let mut offset = scroll.offset();
                                offset.y += scroll.bounds().top() - top;
                                scroll.set_offset(offset);
                                window.refresh();
                            });
                        }
                    })
                    .child(content),
            )
            .test_support()
            .into_any_element()
    }

    /// The pointer came over a routed row, or left it.
    fn point(&mut self, key: &RowKey, over: bool, cx: &mut Context<Self>) {
        if over {
            self.pointed = Some(key.clone());
        } else if self.pointed.as_ref() == Some(key) {
            self.pointed = None;
        }
        cx.notify();
    }

    /// A press on a raced row: its race is shown, or its sentence again.
    fn open_or_close(&mut self, key: &RowKey, cx: &mut Context<Self>) {
        if !self.opened.remove(key) {
            self.opened.clear();
            self.opened.insert(key.clone());
        }
        self.destination = None;
        cx.notify();
    }

    /// Reserve the whole action so hover cannot rewrap the sentence.
    fn routed_row(
        &mut self,
        r: Row,
        routed: Routed,
        last: Edges,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Routed {
            open,
            key,
            focus,
            lit,
            tunnel,
            host,
        } = routed;
        let stop = div()
            .relative()
            .id(gpui_kit::SharedString::from(format!("show-in:{key}")))
            .cursor_pointer()
            .child(
                badge(format!("Show in {}", r.badge), t)
                    .border_1()
                    .border_color(t.line_strong)
                    .bg(t.panel)
                    .px(px(7.))
                    .py(px(1.))
                    .opacity(f32::from(lit)),
            )
            .child(
                badge(r.badge.clone(), t)
                    .absolute()
                    .right_0()
                    .top_0()
                    .opacity(f32::from(!lit)),
            )
            .track_focus(&focus)
            .keys()
            .on_click(cx.listener(move |_, _, _, cx| {
                // Its own press: it doesn't open or close the row.
                cx.stop_propagation();
                cx.emit(ShowIn(tunnel.clone(), host.clone()));
            }))
            .test_support()
            .into_any_element();
        let opened = open.then(|| story::explanation(&r, self.destination, t));
        row(
            r,
            opened,
            Some(stop),
            None,
            last,
            t,
            Some(Toggle {
                focus: self.summaries[&key].clone(),
                key,
                cx,
            }),
        )
        .into_any_element()
    }
}

/// A day with no rows says so.
fn nothing(title: &str, t: &Theme, cx: &mut Context<Log>) -> Div {
    div()
        .my(px(12.))
        .p(px(16.))
        .rounded(px(8.))
        .bg(t.surface)
        .child(format!("No matching entries for {}.", title.to_lowercase()))
        .child(
            div().mt(px(12.)).flex().child(
                outline_button("reset-log", "Show all entries", px(34.), t)
                    .px(px(12.))
                    .keys()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.show = Show::Everything;
                        this.tunnel = None;
                        this.search
                            .update(cx, |field, cx| field.set_value("", window, cx));
                        this.filtered();
                        cx.notify();
                    }))
                    .test_support(),
            ),
        )
}

/// A routed row's tunnel and host, whether it's lit (pointed at, the
/// keyboard on it, or open), and whether its race is open.
struct Routed {
    open: bool,
    key: RowKey,
    focus: FocusHandle,
    lit: bool,
    tunnel: String,
    host: String,
}

/// The rows' inset from the window's edges (px); the scrollbar stands in
/// the middle of the right one.
pub(super) const LIST_INSET: f32 = 20.;
/// A row's text from the ends of its highlight.
const ROW_INSET: f32 = 12.;

/// Which row: the same one while new rows come in above it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct RowKey {
    name: String,
    pub at: jiff::Timestamp,
}

impl RowKey {
    pub(super) fn of(day_title: &str, r: &Row) -> Self {
        Self {
            name: format!("{day_title}|{}|{}|{}", r.at, r.index, r.text),
            at: r.at,
        }
    }
}

impl std::fmt::Display for RowKey {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

/// The keys of every row that was raced.
pub(super) fn raced(model: &Model) -> std::collections::HashSet<RowKey> {
    model
        .log_days(Show::Everything, None, "")
        .iter()
        .flat_map(|d| d.rows.iter().map(|r| (&d.title, r)))
        .filter(|(_, r)| r.race.is_some())
        .map(|(day, r)| RowKey::of(day, r))
        .collect()
}

fn tint(color: gpui_kit::Rgba) -> Div {
    div()
        .absolute()
        .left(px(-ROW_INSET))
        .right(px(-ROW_INSET))
        .top(px(4.))
        .bottom(px(4.))
        .rounded(px(8.))
        .bg(color)
}

/// A short name's question's "Use ACME's", one for each tunnel still up
/// that knows it, under its reason: as the panel's row has them, while it
/// can still be answered (waiting-for-you.html). Drawn over the row's
/// reason.
fn uses(
    row: &RowKey,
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

/// One row; `opened`: its race, in its reason's place; `stop` takes the
/// badge's place (a routed row's badge or "Show in"); `under`: what goes
/// under its reason (a question's Use actions).
/// The day's last row lets the line fade under it.
fn row(
    r: Row,
    opened: Option<Div>,
    stop: Option<AnyElement>,
    under: Option<AnyElement>,
    last: Edges,
    t: &Theme,
    action: Option<Toggle>,
) -> Div {
    // What happened, drawn on the day's line (DESIGN.md, "The identity
    // pass"): a routed host branches off with the tick, one left alone is
    // a bar across, an undone one returns, a tunnel's own event is a dot.
    // A question is a sign beside the line.
    let (mark, color, on_line) = match r.kind {
        LogKind::Routed => ("crake/log-sent.svg", t.accent, true),
        LogKind::LeftAlone => ("crake/log-left.svg", t.muted, true),
        LogKind::Undone => ("crake/line-undone.svg", t.muted, true),
        LogKind::System => ("crake/log-event.svg", t.ink, true),
        // A short name's question needs you while its notice shows;
        // nothing was decided, so it's never teal (waiting-for-you.html).
        LogKind::Asked => match &r.question {
            Some(q) if q.waiting => ("crake/help.svg", t.warning, false),
            Some(_) => ("crake/help.svg", t.muted, false),
            None => ("crake/help.svg", t.accent, false),
        },
    };
    let branch = r.kind == LogKind::Routed;
    let mark = if r.kind == LogKind::Undone {
        // One line, off the day's and back to it.
        svg()
            .path(mark)
            .absolute()
            .left(px(TIME))
            .top(px(10.))
            .w(px(46.))
            .h(px(20.))
            .text_color(color)
    } else if on_line {
        svg()
            .path(mark)
            .absolute()
            .left(px(TIME) + if branch { px(21.) } else { px(4.75) })
            .top(px(13.))
            .w(px(16.))
            .h(px(18.))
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
    let row = div()
        .relative()
        .flex()
        .items_start()
        .child(line::line(r.dotted, (last.first, last.last), t))
        .when(branch, |d| {
            d.child(
                svg()
                    .path("crake/log-branch.svg")
                    .absolute()
                    .left(px(TIME))
                    .top(px(9.))
                    .w(px(40.))
                    .h(px(26.))
                    .text_color(t.line_strong),
            )
        })
        .child(mark)
        .child(
            div()
                .w(px(TIME + GUTTER))
                .flex_none()
                .pt(px(12.))
                .font_family(fonts::MONO)
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(t.muted)
                .child(r.time.clone()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .py(px(4.))
                .child(summary(&r, opened.is_none(), action, t.muted))
                .children(opened)
                .children(under),
        );
    let end = |e: AnyElement| div().flex_none().pt(px(10.)).pl(px(12.)).child(e);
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

fn summary(r: &Row, closed: bool, action: Option<Toggle>, muted: gpui_kit::Rgba) -> AnyElement {
    let title = div()
        .flex()
        .items_baseline()
        .gap(px(8.))
        .child(crate::model::machine::said(&r.text, r.machine.as_ref()))
        .when(!r.attempts.is_empty(), |d| {
            d.child(
                div()
                    .flex_none()
                    .text_size(px(13.))
                    .line_height(px(21.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!("{} attempts", r.attempts.len() + 1)),
            )
        });
    let button = div()
        .py(px(8.))
        .text_size(px(14.))
        .line_height(px(20.))
        .child(title)
        .when(closed, |d| {
            d.child(reason(&r.why, r.machine.as_ref(), muted))
        });
    let Some(Toggle { key, cx, focus }) = action else {
        return button.into_any_element();
    };
    button
        .id(gpui_kit::SharedString::from(format!("row:{key}")))
        .track_focus(&focus)
        .cursor_pointer()
        .keys()
        .on_click(cx.listener(move |this, _, _, cx| this.open_or_close(&key, cx)))
        .test_support()
        .into_any_element()
}

/// Why it happened, under its sentence.
fn reason(text: &str, machine: Option<&crake_proto::link::Machine>, ink: gpui_kit::Rgba) -> Div {
    div()
        .mt(px(2.))
        .text_size(px(13.))
        .line_height(px(19.))
        .text_color(ink)
        .map(|d| {
            if machine.is_some() {
                d.child(crate::model::machine::said(text, machine))
            } else {
                d.child(crate::theme::breakable(text))
            }
        })
}

/// The gutter where the line and what leaves it are drawn (the panel's,
/// panel/decisions.rs), beside the time's column.
const GUTTER: f32 = 44.;
/// A drawing on the line: its height, and how far under the row's top.
const MARK_TOP: f32 = 10.;
/// Where a sign that isn't on the line sits (the question).
const SIGN_X: f32 = 20.;

/// The tunnel's badge at a row's end.
fn badge(text: String, t: &Theme) -> Div {
    div()
        .flex_none()
        .px(px(8.))
        .py(px(2.))
        .rounded(px(6.))
        .bg(t.surface)
        .text_color(t.ink)
        .text_size(px(13.))
        .line_height(px(20.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}
