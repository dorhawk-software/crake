//! Tunnel detail's rows on their way out: one you forgot (or unpinned)
//! folds where it stood once craked has let it go, so the rows under it
//! move up instead of jumping.

use std::time::Instant;

use gpui_kit::ElementId;

use super::hosts::ROW_HEIGHT;
use super::*;

/// How long a row that has gone is still kept: well past its fold.
const KEPT: Duration = Duration::from_secs(1);

/// A row whose button asked for it to go.
pub(super) struct Leaving {
    row: HostRow,
    tab: Tab,
    /// Its place in the tab's rows.
    row_index: usize,
    /// Since craked's list has been without it.
    gone: Option<Instant>,
}

impl TunnelDetail {
    /// A row's Forget.
    pub(super) fn forget(&mut self, row_index: usize, row: &HostRow) {
        self.forgotten = Some(row.clone());
        self.leaves(row_index, row);
        self.send(Request::Forget(self.tunnel.clone(), row.target.clone()));
    }

    /// Only after craked's refreshed list confirms the removal. A learned
    /// address cannot be restored as learned: pinning is a different choice.
    pub(super) fn restore_notice(
        &self,
        rows: &[HostRow],
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let row = self.forgotten.as_ref()?;
        if rows.iter().any(|r| r.target == row.target) {
            return None;
        }
        let label = if row.kind == RowKind::Learned {
            "Pin address"
        } else {
            "Undo"
        };
        let target = row.target.clone();
        let notice = div()
            .flex()
            .gap(px(12.))
            .items_center()
            .mt(px(3.))
            .mb(px(4.))
            .h(px(34.))
            .px(px(12.))
            .text_size(px(13.))
            .rounded(px(8.))
            .bg(t.surface)
            .child(div().flex_1().min_w_0().truncate().child(format!(
                "Forgot {target}. Its history stays on this computer."
            )))
            .child(
                crate::controls::action("restore-host", label, t)
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| this.restore(cx)))
                    .test_support(),
            )
            .child(
                crate::controls::action("dismiss-forgot", "Close", t)
                    .keys()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.forgotten = None;
                        cx.notify();
                    }))
                    .test_support(),
            );
        Some(crate::motion::arrives("forgot-notice", notice).into_any_element())
    }

    fn restore(&mut self, cx: &mut Context<Self>) {
        let Some(row) = self.forgotten.take() else {
            return;
        };
        let tunnel = self.tunnel.clone();
        let request = match row.kind {
            RowKind::Short => {
                let full = row.name.expect("short names carry the full name");
                self.tab = Tab::Short;
                Request::UseShortName(tunnel, row.target, full)
            }
            RowKind::Added => Request::Add(tunnel, row.target),
            RowKind::Pinned | RowKind::Learned => {
                self.tab = Tab::Pinned;
                Request::Pin(tunnel, vec![row.target])
            }
            RowKind::Direct => unreachable!("direct routes have no Forget button"),
        };
        self.send(request);
        cx.notify();
    }

    /// A row's Pin, or Unpin: that takes it out of Pinned, and Learned
    /// keeps it.
    pub(super) fn pin(&mut self, row_index: usize, row: &HostRow) {
        let (tunnel, target) = (self.tunnel.clone(), row.target.clone());
        if !row.kind.is_kept() {
            return self.send(Request::Pin(tunnel, vec![target]));
        }
        if self.tab == Tab::Pinned {
            self.leaves(row_index, row);
        }
        self.send(Request::Unpin(tunnel, target));
    }

    /// The row at `row_index` was asked to go: it folds when it does.
    fn leaves(&mut self, row_index: usize, row: &HostRow) {
        self.leaving.push(Leaving {
            row: row.clone(),
            tab: self.tab,
            row_index,
            gone: None,
        });
    }

    /// Who has gone from the open tab's `rows`, and who has finished
    /// folding, is back, or stood in another tab.
    pub(super) fn settle_leaving(&mut self, rows: &[&HostRow]) {
        let tab = self.tab;
        self.leaving.retain_mut(|l| {
            if rows.iter().any(|r| r.target == l.row.target) {
                return l.gone.is_none();
            }
            l.tab == tab && l.gone.get_or_insert_with(Instant::now).elapsed() < KEPT
        });
    }

    /// Puts the rows folding among those `built` where each stood.
    pub(super) fn fold_into(
        &self,
        shown: &mut Vec<AnyElement>,
        built: &std::ops::Range<usize>,
        t: &Theme,
        cx: &mut Context<Self>,
    ) {
        for l in self.leaving.iter().filter(|l| l.gone.is_some()) {
            if !(built.start..=built.end).contains(&l.row_index) {
                continue;
            }
            let row = match l.tab {
                Tab::Short => self.short_row(l.row_index, &l.row, t, cx),
                _ => self.host_row(l.row_index, &l.row, t, cx),
            };
            // Its buttons are past pressing.
            let row = row.relative().child(div().absolute().inset_0().occlude());
            let id = ElementId::Name(format!("leaving-{}", l.row.target).into());
            let folding = crate::motion::folds(id, px(ROW_HEIGHT), row);
            shown.insert(l.row_index - built.start, folding.into_any_element());
        }
    }
}
