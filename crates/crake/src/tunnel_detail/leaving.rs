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
        self.leaves(row_index, row);
        self.send(Request::Forget(self.tunnel.clone(), row.target.clone()));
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
