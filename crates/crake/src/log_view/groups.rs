//! Repeated misses stay in the log and in copies. Fold only the display.
use super::*;

const GAP: jiff::SignedDuration = jiff::SignedDuration::from_secs(300);

fn adjacent(newer: &Row, older: &Row, log: &[LogEntry]) -> bool {
    if newer.kind != LogKind::LeftAlone || older.kind != LogKind::LeftAlone {
        return false;
    }
    let gap = newer.at.duration_since(older.at);
    if newer.index != older.index + 1 || gap.is_negative() || gap > GAP {
        return false;
    }
    let a = &log[newer.index];
    let b = &log[older.index];
    a.tunnel == b.tunnel && a.hosts == b.hosts && a.message == b.message && a.reason == b.reason
}

pub(super) fn fold(mut rows: Vec<Row>, log: &[LogEntry], repeats: bool) -> Vec<Row> {
    if repeats {
        return rows;
    }
    let mut result: Vec<Row> = Vec::new();
    while let Some(mut row) = rows.pop() {
        if let Some(older) = result.pop_if(|older| adjacent(&row, older, log)) {
            row.attempts = older.attempts;
            row.attempts.push((older.at, older.time));
        }
        result.push(row);
    }
    result.reverse();
    result
}

impl Log {
    pub(super) fn group_header(&self, rows: &[Row], t: &Theme, cx: &mut Context<Self>) -> Div {
        let model = self.model.read(cx);
        let count = rows.len();
        let repeats = rows
            .iter()
            .zip(rows.iter().skip(1))
            .filter(|(newer, older)| adjacent(newer, older, &model.log))
            .count();
        let noun = if count == 1 { "entry" } else { "entries" };
        let mut header = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(20.))
            .py(px(10.))
            .border_b_1()
            .border_color(t.line)
            .child(
                div()
                    .text_size(px(16.))
                    .line_height(px(22.))
                    .font_weight(FontWeight::BOLD)
                    .child(format!("{count} {noun}")),
            );
        if repeats > 0 && !self.repeats {
            let noun = if repeats == 1 { "repeat" } else { "repeats" };
            header = header.child(
                div()
                    .id("folded-count")
                    .text_color(t.muted)
                    .text_size(px(13.))
                    .child(format!("{repeats} {noun} folded"))
                    .test_support(),
            );
        }
        header = header.child(div().flex_1());
        if repeats > 0 {
            let label = if self.repeats {
                "Group repeats"
            } else {
                "Show repeats"
            };
            header = header.child(
                outline_button("group", label, px(30.), t)
                    .px(px(10.))
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.repeats = !this.repeats;
                        this.motion.replace();
                        cx.notify();
                    }))
                    .test_support(),
            );
        }
        self.with_clear(header, cx)
    }

    pub(super) fn filtering(&self, cx: &Context<Self>) -> bool {
        self.show != Show::Everything
            || self.tunnel.is_some()
            || !self.search.read(cx).value().is_empty()
    }

    fn with_clear(&self, mut header: Div, cx: &mut Context<Self>) -> Div {
        if self.filtering(cx) {
            header = header.child(
                div()
                    .id("clear-filters")
                    .px(px(10.))
                    .py(px(4.))
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .underline()
                    .child("Clear filters")
                    .keys()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.search
                            .update(cx, |field, cx| field.set_value("", window, cx));
                        this.tunnel = None;
                        this.show = Show::Everything;
                        this.filtered();
                        cx.notify();
                    }))
                    .test_support(),
            );
        }
        header
    }
}
