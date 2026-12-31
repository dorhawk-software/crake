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
        let rows = history_rows(model, |key| {
            cx.global::<crate::prefs::Prefs>().dismissed.contains(key)
        });
        let mut list = div()
            .flex_none()
            .border_t_1()
            .border_color(t.line)
            .pb(px(14.))
            .child(self.decisions_heading(model, t, cx));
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
        for (i, mut d) in rows.into_iter().enumerate() {
            prepare_history(&mut d, &model.tunnels);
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
                            .mx(px(SIDE + ROW_INSET))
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

    /// The heading opens the existing explanation: a host shows up there once, and how
    /// long it is kept (hover or click it; Settings' pattern).
    fn decisions_heading(&self, model: &Model, t: &Theme, cx: &mut Context<Self>) -> Div {
        let open = self.help_open;
        let mut q = div().relative().flex_none().child(
            div()
                .id("what-crake-did-help")
                .h(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .cursor_pointer()
                .child("What Crake did")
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
                .left_0()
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
            .pb(px(8.))
            .px(px(16.))
            .flex()
            .items_center()
            .gap(px(6.))
            .text_size(px(14.))
            .font_weight(FontWeight::SEMIBOLD)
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
                ("crake/tray-undone.svg", t.muted, true)
            }
            LogKind::Routed if d.entry.message.starts_with("Pinned") => {
                ("crake/mark-pinned.svg", t.ink, false)
            }
            LogKind::Routed => ("crake/tray-routed.svg", t.accent, true),
            LogKind::Undone => ("crake/tray-undone.svg", t.muted, true),
            LogKind::Asked => ("crake/help.svg", t.accent, false),
            _ => ("crake/tray-left.svg", t.muted, true),
        };
        let at = d.at();
        let selected = at.is_some_and(|stamp| self.history.linked.contains(&stamp));
        let time = div()
            .id(("decision-time", i))
            .track_focus(&self.history.times[i])
            .keys()
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.send(at.map_or(Request::Log, Request::LogAt))
            }))
            .flex_none()
            .font_family(fonts::MONO)
            .text_size(px(13.))
            // On the sentence's first line, however many it takes.
            .line_height(px(20.))
            .text_color(if selected { t.accent } else { t.muted })
            .when(selected, |time| time.underline())
            .child(d.time.clone())
            .test_support();
        // A short name two tunnels know: which one, under the reason.
        let choose = d
            .entry
            .short
            .as_ref()
            .filter(|s| d.action == Some(Action::Use) && s.full.len() > 1)
            .map(|_| self.short_choices(i, &d.entry, t, cx));
        let act = if choose.is_none() {
            self.act(i, &d, t, cx)
        } else {
            None
        };
        // The day's line runs down the rows; the last one lets it fade.
        let line = div()
            .absolute()
            .left(px(LINE_X))
            .top_0()
            // practices-allow pop: the line starts at the first glyph, fixed for each position
            .when(i == 0, |d| d.top(px(10.)))
            .w(px(LINE));
        let line = if last {
            line.bottom_0().bg(gpui_kit::linear_gradient(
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
                .top(px(10.))
                .w(px(GUTTER))
                .h(px(MARK))
                .text_color(color)
        } else {
            svg()
                .path(mark)
                .absolute()
                .left(px(SIGN_X))
                .top(px(11.))
                .size(px(18.))
                .text_color(color)
        };
        div()
            .id(("decision", i))
            .cursor_pointer()
            .on_click(
                cx.listener(move |this, _, _, _| {
                    this.send(at.map_or(Request::Log, Request::LogAt))
                }),
            )
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                if *over {
                    this.history.row = at;
                } else if this.history.row == at {
                    this.history.row = None;
                }
                cx.notify();
            }))
            .relative()
            .mx(px(SIDE + ROW_INSET))
            .pl(px(GUTTER))
            .pr(px(4.))
            .py(px(10.))
            .when(selected, |row| {
                row.child(
                    div()
                        .id(("linked-history", i))
                        .absolute()
                        .left(px(-ROW_INSET))
                        .right(px(-ROW_INSET))
                        .top_0()
                        .bottom_0()
                        .rounded(px(6.))
                        .bg(t.accent_soft)
                        .test_support(),
                )
            })
            .child(line)
            .child(mark)
            .child(
                div()
                    .id(("decision-message", i))
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(14.))
                            .line_height(px(20.))
                            .child(crate::said::said(&d.entry.message).tray_message()),
                    )
                    .child(time)
                    .test_support(),
            )
            .children(d.entry.reason.as_deref().map(|reason| {
                div()
                    .flex()
                    .items_center()
                    // practices-allow pop: action rows reserve the gap through the button's fade
                    .when(act.is_some(), |line| line.mt(px(8.)))
                    .child(
                        div()
                            .id(("decision-reason", i))
                            .flex_1()
                            .min_w_0()
                            .text_size(px(13.))
                            .line_height(px(19.))
                            .text_color(t.muted)
                            .child(crate::said::said(reason)),
                    )
                    .children(act)
            }))
            .children(asked)
            .children(choose)
            .test_support()
            .into_any_element()
    }
}

/// The row's gutter, where the line and what leaves it are drawn.
const GUTTER: f32 = 40.;
/// The line: its left edge in the gutter and its weight (the identity's
/// 1.5 px, centred on 8.75).
const LINE_X: f32 = 8.;
const LINE: f32 = 1.5;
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
    ) -> Option<impl IntoElement + use<>> {
        let offered = d.action.is_some();
        let was = (d.entry.kind == crake_proto::LogKind::Routed && d.entry.reason.is_some())
            .then_some(Action::Undo);
        let action = d.action.clone().or(was)?;
        let display = self.model.read(cx).display_of(d.entry.tunnel.as_deref());
        let label = action_label(&action, d.entry.short.is_some(), &display);
        if offered && d.entry.short.is_none() && matches!(action, Action::Undo | Action::Redo) {
            return Some(
                div().pl(px(12.)).child(
                    div()
                        .id(("paused", i))
                        .text_size(px(13.))
                        .text_color(t.muted)
                        .child(format!("{label} unavailable"))
                        .test_support(),
                ),
            );
        }
        let entry = d.entry.clone();
        let target = if offered { "act" } else { "leaving-action" };
        let button = button((target, i), label, t)
            .px(px(10.))
            .h(px(30.))
            .when(offered, |b| {
                b.keys().on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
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
        let mut actions = div();
        let Some(waiting) = self.model.read(cx).answerable(entry) else {
            return actions;
        };
        for (j, (tunnel, full)) in waiting.choices.iter().enumerate() {
            let display = self.model.read(cx).display_of(Some(tunnel));
            let request = Request::UseShortName(tunnel.clone(), waiting.name.clone(), full.clone());
            actions = actions.child(
                question::choice(j, full, t).child(
                    question::answer(
                        ("use-short", i * CHOICES + j),
                        format!("Use {}", crate::model::waiting::possessive(&display)),
                        t,
                    )
                    .keys()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.send(request.clone());
                    }))
                    .test_support(),
                ),
            );
        }
        actions
    }
}

/// Room for this many tunnels' "Use …" per row in their ids.
const CHOICES: usize = 8;

/// Only connected tunnels have a current route to undo.
fn prepare_history(d: &mut Decision, tunnels: &[crate::client::Tunnel]) {
    if d.entry.kind != crake_proto::LogKind::Routed {
        return;
    }
    // Keep an earlier, superseded route as a single link to the full record.
    if d.superseded {
        d.entry.reason = None;
    }
    if d.action == Some(Action::Undo)
        && !tunnels.iter().any(|t| {
            Some(&t.name) == d.entry.tunnel.as_ref()
                && t.is() == crake_proto::TunnelState::Connected
        })
    {
        d.action = None;
    }
}

fn action_label(action: &Action, short: bool, label: &str) -> String {
    match (action, short) {
        (Action::Undo, true) => "Forget name".to_owned(),
        (Action::Redo, true) => "Use name".to_owned(),
        (Action::Undo, false) => "Undo".to_owned(),
        (Action::Redo, false) => "Redo".to_owned(),
        (Action::Send, _) => format!("Send through {label}"),
        (Action::Use, _) => format!("Use {}", crate::model::waiting::possessive(label)),
    }
}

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

fn history_rows(model: &Model, dismissed: impl Fn(&str) -> bool) -> Vec<Decision> {
    let rows = model.decisions(DECISIONS);
    rows.into_iter()
        .filter_map(|mut d| {
            if d.action == Some(Action::Send) {
                if !dismissed(&format!("leave:{}", d.entry.ts)) {
                    return None;
                }
                d.action = None;
                d.entry.kind = crake_proto::LogKind::LeftAlone;
                d.entry.message = format!("Left {} alone.", d.entry.hosts[0]);
                d.entry.reason = Some("You chose to leave it alone.".into());
            }
            Some(d)
        })
        .collect()
}
