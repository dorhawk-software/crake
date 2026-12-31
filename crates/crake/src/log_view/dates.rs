//! Day navigation follows the retained log, independently of the filters.
use super::*;
use jiff::civil::Date;

fn title(date: Date) -> String {
    let today = jiff::ZonedDateTime::now().date();
    if date == today {
        "Today".into()
    } else if today.yesterday().ok() == Some(date) {
        "Yesterday".into()
    } else if today.yesterday().and_then(|d| d.yesterday()).ok() == Some(date) {
        "Two days ago".into()
    } else {
        date.strftime("%A %-d %B").to_string()
    }
}

fn calendar(log: &[LogEntry]) -> Vec<Date> {
    let mut dates = vec![jiff::ZonedDateTime::now().date()];
    let zone = jiff::tz::TimeZone::system();
    dates.extend(log.iter().rev().filter_map(|e| {
        Some(
            e.ts.parse::<jiff::Timestamp>()
                .ok()?
                .to_zoned_datetime(zone.clone())
                .date(),
        )
    }));
    dates.dedup();
    dates
}

impl Log {
    pub(super) fn today_head(&self, model: &Model, t: &Theme, cx: &mut Context<Self>) -> Div {
        use day_chart::{MIN_WIDTH, bin_minutes, hm};
        let (a, b) = self.span();
        let mut head = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(self.day_picker(&model.log, t, cx))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(t.muted)
                    .child(self.amount(model)),
            )
            .child(div().flex_1());
        if self.view.is_some() {
            let bin = bin_minutes(b - a, self.chart_geometry.get().1.max(MIN_WIDTH));
            head = head.child(
                div()
                    .font_family(fonts::MONO)
                    .text_size(px(12.))
                    .text_color(t.muted)
                    .child(format!("{}–{} · {bin}-minute bars", hm(a), hm(b))),
            );
        }
        if b - a > MIN_SPAN {
            head = head.child(
                outline_button("zoom", "Zoom in", px(30.), t)
                    .px(px(10.))
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| {
                        let (a, b) = this.span();
                        let at = this.opened.iter().next().map_or((a + b) / 2., |key| {
                            let at = key.at.to_zoned_datetime(jiff::tz::TimeZone::system());
                            (at.hour() as f32 * crate::units::MINUTES_PER_HOUR_F
                                + at.minute() as f32)
                                .clamp(a, b)
                        });
                        this.zoom(at, 1. / 2.);
                        cx.notify();
                    }))
                    .test_support(),
            );
        }
        if self.view.is_some() {
            head = head.child(
                outline_button("whole-day", "Whole day", px(30.), t)
                    .px(px(10.))
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.view = None;
                        cx.notify();
                    }))
                    .test_support(),
            );
        }
        head
    }

    pub(super) fn amount(&self, model: &Model) -> String {
        const BYTES_PER_MB: f64 = 1_000_000.;
        let traffic = model.day_traffic(self.date());
        if traffic.is_empty() {
            return "No traffic recorded".to_owned();
        }
        let total = traffic.iter().map(|sample| sample.value).sum::<u64>() as f64 / BYTES_PER_MB;
        format!("{total:.0} MB · All traffic")
    }
    pub(super) fn date(&self) -> Date {
        self.date
            .unwrap_or_else(|| jiff::ZonedDateTime::now().date())
    }

    pub(super) fn current_day(&self, cx: &Context<Self>) -> Day {
        let date = self.date();
        let rows = self
            .days(cx)
            .into_iter()
            .find(|day| {
                day.rows[0]
                    .at
                    .to_zoned_datetime(jiff::tz::TimeZone::system())
                    .date()
                    == date
            })
            .map(|day| day.rows)
            .unwrap_or_default();
        Day {
            title: title(date),
            rows,
        }
    }

    fn set_day(&mut self, date: Date, cx: &mut Context<Self>) {
        self.motion.replace();
        self.date = (date != jiff::ZonedDateTime::now().date()).then_some(date);
        self.view = None;
        self.hover = None;
        self.hidden = None;
        self.destination = None;
        self.opened.clear();
        self.picking_day = false;
        self.days_scroll.set_offset(Default::default());
        cx.notify();
    }

    pub(super) fn footer(&self, log: &[LogEntry], t: &Theme, cx: &mut Context<Self>) -> Div {
        let dates = calendar(log);
        let date = self.date();
        let older = dates.iter().copied().find(|d| *d < date);
        let newer = dates.iter().rev().copied().find(|d| *d > date);
        let button = |id, date| {
            outline_button(id, title(date), px(34.), t)
                .px(px(12.))
                .keys()
                .on_click(cx.listener(move |this, _, _, cx| this.set_day(date, cx)))
                .test_support()
        };
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(20.))
            .py(px(12.))
            .border_t_1()
            .border_color(t.line)
            .children(older.map(|date| button("earlier", date)))
            .child(
                div()
                    .flex_1()
                    .text_size(px(13.))
                    .text_color(t.muted)
                    .child("Search filters the list for this day."),
            )
            .children(newer.map(|date| button("newer", date)))
    }

    fn day_button(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        div().relative().child(
            outline_button(
                "day",
                div()
                    .flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(px(12.))
                    .child(title(self.date()))
                    .child(
                        svg()
                            .path("crake/chevron-down.svg")
                            .size(px(14.))
                            .text_color(t.ink),
                    ),
                px(34.),
                t,
            )
            .min_w(px(144.))
            .px(px(12.))
            .text_size(px(15.))
            .keys()
            .on_click(cx.listener(|this, _, _, cx| {
                this.picking_day = !this.picking_day;
                cx.notify();
            }))
            .test_support(),
        )
    }

    pub(super) fn day_picker(&self, log: &[LogEntry], t: &Theme, cx: &mut Context<Self>) -> Div {
        let mut picker = self.day_button(t, cx);
        if self.picking_day {
            let mut menu = div()
                .id("log-dates")
                .absolute()
                .top(px(36.))
                .left_0()
                .w(px(212.))
                .max_h(px(280.))
                .overflow_y_scroll()
                .rounded(px(6.))
                .bg(t.panel)
                .border_1()
                .border_color(t.line_strong);
            for (i, date) in calendar(log).into_iter().enumerate() {
                menu = menu.child(
                    div()
                        .id(("day-option", i))
                        .px(px(12.))
                        .py(px(6.))
                        .cursor_pointer()
                        .child(title(date))
                        .keys()
                        .feedback()
                        .fill(t.panel, t.accent_soft)
                        .on_click(cx.listener(move |this, _, _, cx| this.set_day(date, cx)))
                        .test_support(),
                );
            }
            picker = picker.child(gpui_kit::deferred(menu.occlude()).with_priority(1));
        }
        picker
    }
}
