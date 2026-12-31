//! Tunnel detail: the hosts in their tabs (learned, pinned, from the
//! gateway, and short names once there are any) with Pin and Forget, and
//! Add a host.

use super::*;
use crate::motion::HoverExt as _;
use crate::units::{SECS_PER_DAY as DAY, SECS_PER_HOUR as HOUR, SECS_PER_MINUTE as MINUTE};

/// A host's name in a row (px).
pub(super) const HOST_SIZE: f32 = 14.;
/// Used within this many seconds: "now".
const JUST_NOW: u64 = 90;

impl TunnelDetail {
    /// The tabs, their rows, and "Add a host".
    pub(super) fn hosts(
        &mut self,
        tunnel: &Tunnel,
        rows: &[HostRow],
        failed: Option<String>,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let gateway = gateway_rows(tunnel);
        let mut learned: Vec<&HostRow> = rows
            .iter()
            .filter(|r| {
                r.kind == RowKind::Learned || (r.kind == RowKind::Pinned && r.learned.is_some())
            })
            .collect();
        // Newest first.
        learned.sort_by_key(|r| std::cmp::Reverse(r.learned.as_ref().map_or(0, |l| l.0)));
        // Kept until forgotten: what was added (newest first, as craked
        // lists it) and pinned hosts, or short names in their tab.
        let kept: fn(RowKind) -> bool = if self.tab == Tab::Short {
            |kind| kind == RowKind::Short
        } else {
            RowKind::is_kept
        };
        let pinned: Vec<&HostRow> = rows.iter().filter(|r| kept(r.kind)).collect();
        match self.tab {
            Tab::Learned => self.settle_leaving(&learned),
            Tab::Pinned | Tab::Short => self.settle_leaving(&pinned),
            Tab::Gateway => self.leaving.clear(),
        }
        let counts = tab_counts(rows, gateway.len());
        let short = counts[TABS - 1] > 0 || self.tab == Tab::Short;

        let mut bar = crate::controls::tab_bar(t.line).gap(px(20.));
        for (i, (tab, label)) in [
            (Tab::Learned, "Learned"),
            (Tab::Pinned, "Pinned"),
            (Tab::Gateway, "From the gateway"),
            (Tab::Short, "Short names"),
        ]
        .into_iter()
        .enumerate()
        .filter(|(_, (tab, _))| *tab != Tab::Short || short)
        {
            let selected = self.tab == tab;
            bar = bar.child(
                div()
                    .id(("tab", i))
                    .h(px(35.))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .border_b_2()
                    .border_color(if selected {
                        t.accent
                    } else {
                        gpui_kit::transparent_black().into()
                    })
                    .text_color(if selected { t.ink } else { t.muted })
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .child(label)
                    .child(
                        div()
                            .font_weight(FontWeight::NORMAL)
                            .text_color(t.muted)
                            .child(counts[i].to_string()),
                    )
                    .keys()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tab = tab;
                        this.selected = None;
                        this.shown_host = None;
                        cx.notify();
                    }))
                    .test_support(),
            );
        }

        let (list, empty) = self.rows_list(&learned, &pinned, &gateway, t, window, cx);
        let over = self.kept(tunnel, rows, t, cx);
        let nothing = nothing_line(self.tab, tunnel);

        let takes = self.hint(tunnel, window, cx);
        div()
            .pt(px(16.))
            .px(px(24.))
            .children(super::limit::above_hosts(tunnel, t, cx))
            .child(bar)
            .children(over.asked)
            .children(
                self.restore_notice(rows, t, cx)
                    .or_else(|| over.line.map(IntoElement::into_any_element)),
            )
            .child(list)
            .when(empty, |d| {
                d.child(div().py(px(24.)).text_color(t.muted).child(nothing))
            })
            .child(self.rules(tunnel, takes, t, cx))
            .child(div().pb(px(16.)).when_some(failed, |d, text| {
                d.child(
                    div()
                        .pt(px(10.))
                        .text_size(px(13.))
                        .text_color(t.danger)
                        .child(text),
                )
            }))
    }

    /// A tab's rows: only those in view built, spacers for the rest
    /// (hundreds of hosts took 20 ms or more a frame, every frame, until
    /// 2026-10-27); and whether the tab has none.
    fn rows_list(
        &self,
        learned: &[&HostRow],
        pinned: &[&HostRow],
        gateway: &[(String, String, String)],
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Div, bool) {
        let places = match self.tab {
            Tab::Learned => self.places(learned),
            Tab::Pinned | Tab::Short => self.places(pinned),
            Tab::Gateway => Places::of(gateway.len()),
        };
        let count = places.count;
        let body = crate::controls::scroll_handle(super::BODY, window, cx);
        // Opened on a host: scroll its row into view, a row's height below
        // the top, once the rows and where they start are known.
        if let (true, Some(top), Some(host)) = (
            self.scroll_to_host.get(),
            self.rows_top.get(),
            self.shown_host.as_deref(),
        ) {
            let list = if self.tab == Tab::Pinned {
                pinned
            } else {
                learned
            };
            if let Some(i) = list.iter().position(|r| r.target == host) {
                let to = top + places.top(i) - ROW_HEIGHT;
                body.set_offset(gpui_kit::point(px(0.), px(-to.max(0.))));
                self.scroll_to_host.set(false);
            }
        }
        let range = self
            .rows_top
            .get()
            .map_or(0..count.min(FIRST_DRAWN), |top| {
                places.in_view(in_sight(&body, top))
            });
        let before = places.top(range.start);
        let after = places.top(count) - places.top(range.end);
        let mut shown: Vec<AnyElement> = match self.tab {
            Tab::Learned => learned[range.clone()]
                .iter()
                .zip(range.clone())
                .map(|(r, i)| self.host_row(i, r, t, cx).into_any_element())
                .collect(),
            Tab::Pinned => pinned[range.clone()]
                .iter()
                .zip(range.clone())
                .map(|(r, i)| self.host_row(i, r, t, cx).into_any_element())
                .collect(),
            Tab::Short => pinned[range.clone()]
                .iter()
                .zip(range.clone())
                .map(|(r, i)| self.short_row(i, r, t, cx).into_any_element())
                .collect(),
            Tab::Gateway => gateway[range.clone()]
                .iter()
                .zip(range.clone())
                .map(|((host, how, used), i)| {
                    row_frame()
                        .child(icon("crake/mark-gateway.svg", t.muted))
                        .child(host_text(
                            i,
                            RowText {
                                host: host.clone(),
                                how_text: how.clone(),
                            },
                            t,
                            cx,
                        ))
                        .child(used_text(used.clone(), t))
                        .child(
                            div()
                                .w(px(ACTIONS))
                                .flex_none()
                                .flex()
                                .justify_end()
                                .text_size(px(13.))
                                .text_color(t.muted)
                                .child("Set by the gateway"),
                        )
                        .into_any_element()
                })
                .collect(),
        };
        let empty = shown.is_empty();
        self.fold_into(&mut shown, &range, t, cx);

        // Where the rows start, for the next frame's; drawn again at once
        // when the rows in view aren't the ones built.
        let (top, built) = (self.rows_top.clone(), range);
        let measure = canvas(
            move |bounds, window, _| {
                let at = f32::from(bounds.top())
                    - f32::from(body.bounds().top())
                    - f32::from(body.offset().y);
                top.set(Some(at));
                let wanted = places.in_view(in_sight(&body, at));
                if wanted != built {
                    window.refresh();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let list = div()
            .relative()
            .child(div().h(px(before)))
            .children(shown)
            .child(div().h(px(after)))
            .child(measure);
        (list, empty)
    }

    pub(super) fn host_row(&self, i: usize, r: &HostRow, t: &Theme, cx: &mut Context<Self>) -> Div {
        let added = r.kind == RowKind::Added;
        let pinned = r.kind.is_kept();
        let icon_path = host_icon(pinned);
        let used = used_ago(r.used_ago.map(Duration::from_secs));
        let (row, forgotten) = (r.clone(), r.clone());
        let (danger, surface) = (t.danger, t.surface);
        let highlighted = self.shown_host.as_deref() == Some(r.target.as_str());
        div().child(
            row_frame()
                .id(("detail-host", i))
                .feedback()
                .fill(
                    if highlighted { t.accent_soft } else { t.panel },
                    t.accent_soft,
                )
                .child(div().self_start().child(icon(icon_path, t.accent)))
                // Beside the first name, wherever the names end.
                .items_start()
                .child(self.names(i, r, t, cx))
                .child(beside_a_name().child(used_text(used, t)))
                .child(
                    beside_a_name()
                        .w(px(ACTIONS))
                        .gap(px(8.))
                        .justify_end()
                        .children((!added).then(|| {
                            row_button(("pin", i), if pinned { "Unpin" } else { "Pin" }, t)
                                .feedback()
                                .fill(t.panel, surface)
                                .keys()
                                .on_click(cx.listener(move |this, _, _, _| this.pin(i, &row)))
                                .test_support()
                        }))
                        .child(
                            row_button(("forget", i), "Forget", t)
                                .feedback()
                                .fill(t.panel, surface)
                                .ink(t.ink, danger)
                                .keys()
                                .on_click(cx.listener(move |this, _, _, _| {
                                    this.forget(i, &forgotten);
                                }))
                                .test_support(),
                        ),
                ),
        )
    }
}

fn host_icon(pinned: bool) -> &'static str {
    if pinned {
        "crake/mark-pinned.svg"
    } else {
        "crake/mark-routed.svg"
    }
}

/// When a host last carried traffic; nothing when it never did.
fn used_ago(ago: Option<Duration>) -> String {
    let Some(secs) = ago.map(|ago| ago.as_secs()) else {
        return String::new();
    };
    match secs {
        _ if secs < JUST_NOW => "Used now".to_owned(),
        ..HOUR => format!("Used {} min ago", secs / MINUTE),
        HOUR..DAY => format!("Used {} h ago", secs / HOUR),
        _ if secs / DAY == 1 => "Yesterday".to_owned(),
        _ => format!("{} days ago", secs / DAY),
    }
}

/// Learned, Pinned, From the gateway, Short names.
const TABS: usize = 4;

/// A host row's height: its two lines, 13 px above and below.
pub(super) const ROW_HEIGHT: f32 = 67.;
/// The column of a row's buttons: one width, so the times end on one edge.
pub(super) const ACTIONS: f32 = 150.;
/// Rows built beyond those in view, each way (a fast scroll's next frame
/// still finds rows there).
const OVERSCAN: usize = 20;
/// Rows built before the list was first drawn: more than a screen's.
const FIRST_DRAWN: usize = 40;

/// Where a tab's rows stand: `ROW_HEIGHT` apart, but for those opened to
/// all their names.
pub(super) struct Places {
    pub count: usize,
    pub opened: Vec<OpenedRow>,
}

pub(super) struct OpenedRow {
    pub index: usize,
    /// How much taller than the others.
    pub extra: gpui_kit::Pixels,
}

impl Places {
    pub(super) const fn of(row_count: usize) -> Self {
        Self {
            count: row_count,
            opened: Vec::new(),
        }
    }

    /// Where the row at `index` starts, below the first one's top.
    pub(super) fn top(&self, index: usize) -> f32 {
        let above = self.opened.iter().filter(|row| row.index < index);
        index as f32 * ROW_HEIGHT + above.map(|row| f32::from(row.extra)).sum::<f32>()
    }

    /// The rows to build for a view from `view.start` to `view.end` below
    /// the first row's top.
    pub(super) fn in_view(&self, view: std::ops::Range<f32>) -> std::ops::Range<usize> {
        let rows = 0..self.count;
        let first = rows.clone().take_while(|i| self.top(i + 1) <= view.start);
        let last = rows.take_while(|i| self.top(*i) < view.end);
        first.count().saturating_sub(OVERSCAN)..(last.count() + OVERSCAN).min(self.count)
    }
}

/// The part of the list in sight, below its first row's top (`rows_top`
/// into what scrolls).
fn in_sight(body: &gpui_kit::ScrollHandle, rows_top: f32) -> std::ops::Range<f32> {
    let start = -f32::from(body.offset().y) - rows_top;
    start..start + f32::from(body.bounds().size.height)
}

/// What stands beside a row's first name, as tall as a row that isn't open:
/// opening it moves nothing here.
fn beside_a_name() -> Div {
    div()
        .h(px(ROW_HEIGHT - 28.))
        .flex_none()
        .flex()
        .items_center()
}

/// Each tab's count: learned hosts, pinned ones, the gateway's. A learned
/// host since pinned shows in Learned too, but counts once, under Pinned
/// (design/proposals/critique-2026-10-15, 5).
/// What an empty tab says; a full tunnel has no "yet".
fn nothing_line(tab: Tab, tunnel: &Tunnel) -> String {
    let display = &tunnel.display;
    match tab {
        Tab::Learned if tunnel.full_tunnel => {
            format!("Everything goes through {display}: there is nothing to learn.")
        }
        Tab::Learned => format!("Nothing learned through {display} yet."),
        _ => "Nothing here.".to_owned(),
    }
}

pub(super) fn tab_counts(rows: &[HostRow], gateway: usize) -> [usize; TABS] {
    let of = |kind: RowKind| rows.iter().filter(|r| r.kind == kind).count();
    let kept = rows.iter().filter(|r| r.kind.is_kept()).count();
    [of(RowKind::Learned), kept, gateway, of(RowKind::Short)]
}

/// "Added by you · build.acme.internal and every name under it · 4
/// addresses": which names a pattern takes (design/proposals/patterns.html,
/// as the user picked it on 2026-12-02).
pub(crate) fn added_how(r: &HostRow) -> String {
    let mut how = "Added by you".to_owned();
    let target = r.target.as_str();
    if let Some(domain) = target
        .strip_prefix("**.")
        .filter(|rest| !rest.contains('*'))
    {
        how += &format!(" \u{b7} {domain} and every name under it");
    } else if target.contains("**") {
        how += " \u{b7} names that fit it, and names under them";
    } else if target.contains('*') {
        how += " \u{b7} names that fit it, not names under them";
    }
    match r.addresses {
        None => {}
        Some(0) => how += " \u{b7} no address yet",
        Some(1) => how += " \u{b7} 1 address",
        Some(n) => how += &format!(" \u{b7} {n} addresses"),
    }
    how
}

pub(super) fn row_frame() -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .py(px(10.))
        .px(px(12.))
        .mb(px(8.))
        .rounded(px(8.))
}

pub(super) fn icon(path: &'static str, color: gpui_kit::Rgba) -> impl IntoElement {
    svg().path(path).size(px(20.)).flex_none().text_color(color)
}

/// What a row says: its host, and how it got there.
pub(super) struct RowText {
    // practices-allow types: a name, an address or a network, shown as it is
    pub host: String,
    pub how_text: String,
}

/// A row's host (its whole name on hover, copied on a click:
/// `full_name`) and how it got there. `i`: the row's place in its tab.
pub(super) fn host_text(i: usize, text: RowText, t: &Theme, cx: &gpui_kit::App) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .child(crate::full_name::host_name(
            ("host-name", i),
            text.host,
            HOST_SIZE,
            t,
            cx,
        ))
        // One line, so every row is ROW_HEIGHT.
        .child(
            how_line(t.muted)
                .truncate()
                // A name in it (`**.x`'s x) in mono, as hosts are.
                .child(crate::said::said(&text.how_text)),
        )
}

/// How a host got there: the line under its names.
pub(super) fn how_line(muted: gpui_kit::Rgba) -> Div {
    div()
        .text_size(px(13.))
        .line_height(px(19.))
        .text_color(muted)
}

/// When the host was last used, right-aligned to one edge; a pinned host
/// shows nothing here (its line says it's kept).
pub(super) fn used_text(used: String, t: &Theme) -> impl IntoElement {
    div()
        .w(px(108.))
        .flex_none()
        .flex()
        .justify_end()
        .text_size(px(13.))
        .text_color(t.muted)
        .child(used)
}

/// A host's action: quiet, no border, so the host leads; still there at
/// rest for a screen share. Its caller fills it when pointed at (Forget
/// turns red too; design/proposals/critique-2026-10-15, 5).
/// Pin, Unpin, Forget: quiet bordered buttons, as the screen draws them
/// (tunnel-detail.html; bare bold text had weighed as much as the host).
pub(super) fn row_button(
    id: impl Into<gpui_kit::ElementId>,
    label: &'static str,
    t: &Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(34.))
        .text_size(px(13.))
        .px(px(12.))
        .flex()
        .items_center()
        .border_1()
        .border_color(t.line_strong)
        .rounded(px(6.))
        .bg(t.panel)
        .text_color(t.ink)
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .child(label)
}

/// "Learned at 13:21 · no answer directly".
pub(crate) fn learned_how(r: &HostRow) -> String {
    let Some((at, how)) = &r.learned else {
        return "Learned earlier".to_owned();
    };
    let why = match how.as_str() {
        "probe" => "no answer directly",
        "dns" | "inside" => "name only exists inside",
        "split" => "public name, private address",
        "you" => "added by you",
        _ => "",
    };
    let when = jiff::Timestamp::from_second(*at as i64)
        .ok()
        .map(|ts| ts.to_zoned_datetime(jiff::tz::TimeZone::system()))
        .map(|z| {
            if z.date() == jiff::ZonedDateTime::now().date() {
                format!("Learned at {}", z.strftime("%H:%M"))
            } else {
                format!("Learned on {}", z.strftime("%-d %b"))
            }
        })
        .unwrap_or_else(|| "Learned earlier".to_owned());
    if why.is_empty() {
        when
    } else {
        format!("{when} \u{b7} {why}")
    }
}

/// What the gateway set: its DNS servers and the networks it pushed.
pub(super) fn gateway_rows(tunnel: &Tunnel) -> Vec<(String, String, String)> {
    let up = tunnel.state == "connected";
    let display = &tunnel.display;
    tunnel
        .dns
        .iter()
        .map(|d| {
            (
                d.clone(),
                format!("{display}\u{2019}s DNS server"),
                if up { "Used now" } else { "\u{2014}" }.to_owned(),
            )
        })
        .chain(tunnel.split_include.iter().map(|n| {
            (
                n.clone(),
                format!("Pushed when {display} connects"),
                "\u{2014}".to_owned(),
            )
        }))
        .collect()
}
