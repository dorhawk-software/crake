//! The panel's “What Crake did”: the latest decisions, with Undo or Redo.

use crake_proto::LogEntry;

use super::*;

/// A new decision's row slides in over this many ms.
const SLIDES_IN: Duration = Duration::from_millis(220);

impl Panel {
    pub(super) fn decisions(
        &self,
        model: &Model,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let rows = model.decisions(DECISIONS);
        let mut list = div().pb(px(2.)).child(self.decisions_heading(model, t, cx));
        let last = rows.len().saturating_sub(1);
        if rows.is_empty() {
            list = list.child(
                div()
                    .px(px(18.))
                    .pb(px(12.))
                    .text_size(px(13.))
                    .text_color(t.muted)
                    .child("Nothing yet. Crake routes nothing until something needs a tunnel."),
            );
        }
        for (i, d) in rows.into_iter().enumerate() {
            // A decision made while the panel is open slides in from above.
            let arrived = self.motion.arrival(&d.entry.ts);
            // Crake's first route says so, once; a route another tunnel
            // answered for too keeps its question (moments A and C).
            let notice = self.first_route_notice(&d, model, t, cx);
            let asked = (d.action == Some(Action::Undo))
                .then(|| model.also_answered(&d.entry))
                .flatten()
                .filter(|a| {
                    !cx.global::<crate::prefs::Prefs>()
                        .dismissed
                        .contains(&a.keep_key)
                });
            let row = self.decision(i, d, asked, i == last, t, cx);
            let row = match notice {
                // Beside the line, never across it.
                Some(notice) => div()
                    .child(row)
                    .child(
                        div()
                            .relative()
                            .mx(px(18.))
                            .pl(px(GUTTER))
                            .pb(px(14.))
                            .when(i != last, |d| {
                                d.child(
                                    div()
                                        .absolute()
                                        .left(px(LINE_X))
                                        .top_0()
                                        .bottom_0()
                                        .w(px(LINE))
                                        .bg(t.line_strong),
                                )
                            })
                            .child(notice),
                    )
                    .into_any_element(),
                None => row,
            };
            list = list.child(match arrived {
                Some(at) => {
                    let p = Run::new(at, SLIDES_IN).eased(window, cx);
                    div()
                        .relative()
                        .top(px(-6. * (1. - p)))
                        .opacity(p)
                        .child(row)
                        .into_any_element()
                }
                None => row,
            });
        }
        list
    }

    /// "What Crake did", and its "?": a host shows up there once, and how
    /// long it is kept (hover or click it; Settings' pattern).
    fn decisions_heading(&self, model: &Model, t: &Theme, cx: &mut Context<Self>) -> Div {
        let open = self.help_open;
        let mut q = div().relative().flex_none().child(
            div()
                .id("what-crake-did-help")
                .size(px(18.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .child(
                    svg()
                        .path("crake/help.svg")
                        .size(px(15.))
                        // practices-allow pop: pointed at, as every control answers the pointer
                        .text_color(if open { t.accent } else { t.muted }),
                )
                .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                    this.help_open = *hovered;
                    cx.notify();
                }))
                // A click lands after the hover that opened it: it keeps
                // it open (moving away closes it).
                .keys()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.help_open = true;
                    cx.notify();
                }))
                .test_support(),
        );
        if open {
            let paragraphs = model.what_crake_did_help();
            let example = paragraphs.last().is_some_and(|p| p.starts_with("Example:"));
            let count = paragraphs.len();
            let mut card = div()
                .id("what-crake-did-card")
                .absolute()
                .top(px(24.))
                .left(px(-96.))
                .w(px(340.))
                .py(px(10.))
                .px(px(12.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .bg(t.panel)
                .border_1()
                .border_color(t.line_strong)
                .rounded(px(8.))
                .font_weight(FontWeight::NORMAL)
                .text_size(px(13.))
                .line_height(px(19.))
                .text_color(t.ink);
            for (i, para) in paragraphs.into_iter().enumerate() {
                let muted = example && i + 1 == count;
                // practices-allow pop: the card's own text, drawn once as it opens
                card = card.child(div().when(muted, |d| d.text_color(t.muted)).child(para));
            }
            q = q.child(gpui_kit::deferred(card.occlude().test_support()).with_priority(2));
        }
        div()
            .pt(px(14.))
            .pb(px(10.))
            .px(px(18.))
            .flex()
            .items_center()
            .gap(px(6.))
            .text_size(px(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .child("What Crake did")
            .child(q)
    }

    pub(super) fn decision(
        &self,
        i: usize,
        d: Decision,
        asked: Option<crate::model::AlsoAnswered>,
        last: bool,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let asked = asked.map(|a| self.also_answered(i, &d, a, t, cx));
        use crake_proto::LogKind;
        let step = d.entry.short.as_ref().map(|s| s.step);
        // What happened, drawn on the line (DESIGN.md, "The identity
        // pass"): a routed host branches off with the tick, one left alone
        // is a bar across, an undone one returns. A pin and a question are
        // signs beside the line.
        let (mark, color, on_line) = match d.entry.kind {
            // A short name chosen is kept until forgotten, as a pin is.
            _ if step == Some(crake_proto::ShortStep::Chosen) => {
                ("crake/mark-pinned.svg", t.ink, false)
            }
            _ if step == Some(crake_proto::ShortStep::Forgotten) => {
                ("crake/line-undone.svg", t.muted, true)
            }
            LogKind::Routed if d.entry.message.starts_with("Pinned") => {
                ("crake/mark-pinned.svg", t.ink, false)
            }
            LogKind::Routed => ("crake/line-routed.svg", t.accent, true),
            LogKind::Undone => ("crake/line-undone.svg", t.muted, true),
            LogKind::Asked => ("crake/help.svg", t.accent, false),
            _ => ("crake/line-left-alone.svg", t.muted, true),
        };
        let time = div()
            .flex_none()
            .font_family(fonts::MONO)
            .text_size(px(13.))
            // On the sentence's first line, however many it takes.
            .line_height(px(20.))
            .text_color(t.muted)
            .child(d.time.clone());
        // A short name two tunnels know: which one, under the reason.
        let choices = d.entry.short.as_ref().map_or(0, |s| s.full.len());
        let choose = (d.action == Some(Action::Use) && choices > 1)
            .then(|| self.short_choices(i, &d.entry, t, cx));
        let act = if choose.is_none() {
            self.act(i, &d, t, cx)
        } else {
            None
        };
        // The day's line runs down the rows; the last one lets it fade.
        let line = div().absolute().left(px(LINE_X)).top_0().w(px(LINE));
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
        let mark = if on_line {
            svg()
                .path(mark)
                .absolute()
                .left_0()
                .top_0()
                .w(px(GUTTER))
                .h(px(MARK))
                .text_color(color)
        } else {
            svg()
                .path(mark)
                .absolute()
                .left(px(SIGN_X))
                .top(px(1.))
                .size(px(18.))
                .text_color(color)
        };
        div()
            .relative()
            .mx(px(18.))
            .pl(px(GUTTER))
            // practices-allow pop: the last row's place, as rows come and go
            .pb(px(if last { 6. } else { 14. }))
            .child(line)
            .child(mark)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(14.))
                            .line_height(px(20.))
                            .child(crate::said::said(&d.entry.message)),
                    )
                    .child(time),
            )
            .child(
                div()
                    .flex()
                    .items_start()
                    .mt(px(2.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(13.))
                            .line_height(px(19.))
                            .text_color(t.muted)
                            .child(crate::said::said(
                                d.entry.reason.as_deref().unwrap_or_default(),
                            )),
                    )
                    .children(act),
            )
            .children(asked)
            .children(choose)
            .into_any_element()
    }
}

/// The row's gutter, where the line and what leaves it are drawn.
const GUTTER: f32 = 46.;
/// The line: its left edge in the gutter and its weight (the identity's
/// 1.5 px, centred on 12.75).
const LINE_X: f32 = 12.;
const LINE: f32 = 1.5;
/// How far the line runs under the last row before it has faded.
const LINE_FADES: f32 = 56.;
/// A gradient's angle that runs top to bottom.
const DOWN: f32 = 180.;
/// The height of a drawing on the line.
const MARK: f32 = 20.;
/// Where a sign that isn't on the line sits (the pin, the question).
const SIGN_X: f32 = 20.;

impl Panel {
    /// A decision's button, at the right of its reason. A route undone
    /// since has none: its Undo fades where it stood.
    fn act(
        &self,
        i: usize,
        d: &Decision,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement> {
        let offered = d.action.is_some();
        let was = (d.entry.kind == crake_proto::LogKind::Routed).then_some(Action::Undo);
        let action = d.action.clone().or(was)?;
        let display = self.model.read(cx).display_of(d.entry.tunnel.as_deref());
        let label = match action {
            Action::Undo => "Undo".to_owned(),
            Action::Redo => "Redo".to_owned(),
            Action::Send => format!("Send through {display}"),
            Action::Use => format!("Use {}", crate::model::waiting::possessive(&display)),
        };
        let entry = d.entry.clone();
        let button = button(("act", i), label, t)
            .px(px(11.))
            .h(px(30.))
            .when(offered, |b| {
                b.keys().on_click(cx.listener(move |this, _, _, _| {
                    if let Some(r) = request(&action, &entry, 0) {
                        this.send(r);
                    }
                }))
            })
            .test_support();
        let id = gpui_kit::ElementId::Name(format!("act-{}", d.entry.ts).into());
        let place = div().pl(px(12.)).child(button);
        Some(
            div()
                .flex_none()
                .child(crate::motion::comes(id, offered, place)),
        )
    }

    /// "Use ACME's", "Use Nordbank's": one for each tunnel that knows a
    /// short name, as moment C offers "Use Nordbank".
    fn short_choices(&self, i: usize, entry: &LogEntry, t: &Theme, cx: &mut Context<Self>) -> Div {
        let mut actions = div().flex().items_center().gap(px(16.)).mt(px(6.));
        let full = entry
            .short
            .as_ref()
            .map(|s| s.full.clone())
            .unwrap_or_default();
        for (j, (tunnel, _)) in full.iter().enumerate() {
            let display = self.model.read(cx).display_of(Some(tunnel));
            let entry = entry.clone();
            actions = actions.child(
                crate::controls::action(
                    ("use-short", i * CHOICES + j),
                    format!("Use {}", crate::model::waiting::possessive(&display)),
                    t,
                )
                .keys()
                .on_click(cx.listener(move |this, _, _, _| {
                    if let Some(r) = request(&Action::Use, &entry, j) {
                        this.send(r);
                    }
                }))
                .test_support(),
            );
        }
        actions
    }
}

/// Room for this many tunnels' "Use …" per row in their ids.
const CHOICES: usize = 8;

/// What a decision's button asks of craked: about its hosts, or about its
/// short name (`choice`: which tunnel's full name, for Use; Redo uses the
/// one it had).
pub(super) fn request(action: &Action, entry: &LogEntry, choice: usize) -> Option<Request> {
    let tunnel = entry.tunnel.clone()?;
    let hosts = entry.hosts.clone();
    Some(match (action, &entry.short) {
        (Action::Use | Action::Redo, Some(s)) => {
            let (t, full) = s.full.get(choice)?.clone();
            Request::UseShortName(t, s.name.clone(), full)
        }
        (Action::Undo, Some(s)) => Request::Forget(tunnel, s.name.clone()),
        (Action::Undo, None) => Request::Undo(tunnel, hosts),
        (Action::Redo, None) => Request::Redo(tunnel, hosts),
        (Action::Send, _) => Request::Send(tunnel, hosts),
        (Action::Use, None) => return None,
    })
}
