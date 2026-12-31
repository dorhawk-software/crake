//! Tunnel detail: every name a host goes by. Crake routes its address, so
//! one row stands for all of them: "and 2 more" folds them open
//! (design/proposals/names-of-a-learned-host.html, A; issue #38).

use super::hosts::{OpenedRow, Places, ROW_HEIGHT};
use super::*;

/// The other names an open row shows: ten with the first.
const SHOWN: usize = 9;
const NAME_LINE: f32 = 22.;

/// How a host got there; for one Crake found by its connection, that it
/// has no name.
fn how_it_got_there(row: &HostRow) -> String {
    let unnamed = if row.name.is_none() {
        " \u{b7} Crake saw no name for it"
    } else {
        ""
    };
    match row.kind {
        RowKind::Added => added_how(row),
        RowKind::Pinned if row.learned.is_some() => {
            format!("Pinned \u{b7} {}{unnamed}", learned_how(row))
        }
        RowKind::Pinned => "Pinned \u{b7} kept until you forget it".to_owned(),
        RowKind::Learned | RowKind::Direct | RowKind::Short => learned_how(row) + unnamed,
    }
}

/// How much taller a row with this many other names is, open.
fn extra_px(other_names: usize) -> f32 {
    let counted = usize::from(other_names > SHOWN);
    (other_names.min(SHOWN) + counted) as f32 * NAME_LINE
}

impl TunnelDetail {
    fn is_open(&self, row: &HostRow) -> bool {
        self.opened.contains(&row.target) && !row.also.is_empty()
    }

    /// Where the tab's rows stand.
    pub(super) fn places(&self, rows: &[&HostRow]) -> Places {
        let opened = rows.iter().enumerate().filter(|(_, row)| self.is_open(row));
        Places {
            count: rows.len(),
            opened: opened
                .map(|(index, row)| OpenedRow {
                    index,
                    extra: px(extra_px(row.also.len())),
                })
                .collect(),
        }
    }

    pub(super) fn height_of(&self, row: &HostRow) -> f32 {
        if self.is_open(row) {
            ROW_HEIGHT + extra_px(row.also.len())
        } else {
            ROW_HEIGHT
        }
    }

    /// A row's names and, under them, how it got there.
    pub(super) fn names(&self, i: usize, row: &HostRow, t: &Theme, cx: &Context<Self>) -> Div {
        let how_text = how_it_got_there(row);
        let host = row.name.clone().unwrap_or_else(|| row.target.clone());
        if row.also.is_empty() {
            return hosts::host_text(i, hosts::RowText { host, how_text }, t, cx);
        }
        let open = self.is_open(row);
        let first = crate::full_name::host_name(("host-name", i), host, hosts::HOST_SIZE, t, cx);
        div()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(8.))
                    .child(first)
                    .child(self.more(i, row, t.ink, cx)),
            )
            .child(crate::motion::Disclosure {
                id: ("names", i).into(),
                open,
                body: others(&row.also, t, cx),
                opening: None,
            })
            .child(
                hosts::how_line(t.muted)
                    .flex()
                    .child(crate::motion::comes(
                        "address",
                        open,
                        crate::said::said(&format!("{} \u{b7}\u{a0}", row.target)),
                    ))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .child(crate::said::said(&how_text)),
                    ),
            )
    }

    /// "and 2 more", then "Show fewer".
    fn more(
        &self,
        i: usize,
        row: &HostRow,
        ink: gpui_kit::Rgba,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let words = crate::controls::Words {
            off: format!("and {} more", row.also.len()).into(),
            on: "Show fewer".into(),
        };
        let target = row.target.clone();
        crate::controls::action_look(("names-more", i), ink)
            .flex_none()
            .child(crate::controls::words_turn(self.is_open(row), words))
            .keys()
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.opened.remove(&target) {
                    this.opened.insert(target.clone());
                }
                cx.notify();
            }))
            .test_support()
    }
}

/// The names after the first, a line each; past ten in all, how many more.
// practices-allow types: names as craked sends them, only shown
fn others(names: &[String], t: &Theme, cx: &gpui_kit::App) -> Div {
    let line = || div().h(px(NAME_LINE)).flex().items_center();
    let shown = names.iter().take(SHOWN).enumerate().map(|(i, name)| {
        let name = crate::full_name::host_name(("also-name", i), name, hosts::HOST_SIZE, t, cx);
        line().id(("also", i)).child(name)
    });
    let left = names.len().saturating_sub(SHOWN);
    div().children(shown).when(left > 0, |all| {
        all.child(
            line()
                .text_size(px(13.))
                .text_color(t.muted)
                .child(format!("and {left} more")),
        )
    })
}
