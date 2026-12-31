//! Tunnel detail: how long a tab's hosts stay, and "Forget all…".

use super::*;

/// What "Forget all…" would forget.
#[derive(Clone, Copy)]
struct Forgettable {
    learned_hosts: usize,
    /// Sent direct with Undo.
    undone_hosts: usize,
}

impl Forgettable {
    fn of(rows: &[HostRow]) -> Self {
        let count = |kind: RowKind| rows.iter().filter(|r| r.kind == kind).count();
        Self {
            learned_hosts: count(RowKind::Learned),
            undone_hosts: count(RowKind::Direct),
        }
    }

    fn any(self) -> bool {
        self.learned_hosts + self.undone_hosts > 0
    }

    /// What becomes of them.
    fn after(self) -> String {
        let undone = match self.undone_hosts {
            0 => String::new(),
            n => format!(" The {n} you sent direct with Undo may be learned again."),
        };
        format!(
            "They go direct again, and Crake learns them anew as you use them.{undone} Pinned hosts and those you added stay."
        )
    }
}

/// What stands over a tab's list.
pub(super) struct Over {
    pub line: Option<Div>,
    /// "Forget the 4 hosts Crake learned for ACME?", when asked.
    pub asked: Option<Div>,
}

impl TunnelDetail {
    /// The line over the tab's list: how long its hosts stay, said once and
    /// the same height on every tab, so the list doesn't move between them.
    /// On Learned, "Forget all…" ends it (design/proposals/forget-all.html;
    /// on this line since what-may-go-through.html, 1, A), when something
    /// was learned or sent direct with Undo; asked in place first. A full
    /// tunnel has nothing to keep.
    pub(super) fn kept(
        &mut self,
        tunnel: &Tunnel,
        rows: &[HostRow],
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Over {
        let hosts = Forgettable::of(rows);
        let can = self.tab == Tab::Learned && hosts.any();
        if !can {
            self.confirm_forget_all = false;
        }
        let forget = self.model.read(cx).setting("forget_after_days").to_owned();
        let line = div()
            .pt(px(10.))
            .pb(px(12.))
            .flex()
            .justify_between()
            .line_height(px(19.))
            .text_size(px(13.))
            .text_color(t.muted)
            .child(kept_line(self.tab, &tunnel.display, &forget))
            .when(can, |line| line.child(forget_all(t, cx)));
        let keeps = !tunnel.full_tunnel || self.tab != Tab::Learned;
        Over {
            line: keeps.then_some(line),
            asked: self
                .confirm_forget_all
                .then(|| forget_all_asked(&tunnel.display, hosts, t, cx)),
        }
    }
}

/// "Forget the 4 hosts Crake learned for ACME?", asked in place, with Keep
/// them and Forget all.
fn forget_all_asked(
    display_name: &str,
    hosts: Forgettable,
    t: &Theme,
    cx: &mut Context<TunnelDetail>,
) -> Div {
    let count = hosts.learned_hosts;
    let noun = if count == 1 { "host" } else { "hosts" };
    let question = format!("Forget the {count} {noun} Crake learned for {display_name}?");
    let after = div()
        .mt(px(2.))
        .text_size(px(13.))
        .text_color(t.muted)
        .child(hosts.after());
    let keep = crate::controls::small_button("forget-all-cancel", "Keep them", t.ink, None, t)
        .keys()
        .on_click(cx.listener(|this, _, _, cx| {
            this.confirm_forget_all = false;
            cx.notify();
        }))
        .test_support();
    let forget =
        crate::controls::small_button("forget-all-confirm", "Forget all", t.danger, None, t)
            .keys()
            .on_click(cx.listener(|this, _, _, cx| {
                this.confirm_forget_all = false;
                this.send(Request::ForgetLearned(this.tunnel.clone()));
                cx.notify();
            }))
            .test_support();
    let buttons = div()
        .mt(px(10.))
        .flex()
        .gap(px(8.))
        .child(keep)
        .child(forget);
    crate::controls::asked(t)
        .child(div().font_weight(FontWeight::SEMIBOLD).child(question))
        .child(after)
        .child(buttons)
}

fn forget_all(t: &Theme, cx: &mut Context<TunnelDetail>) -> impl IntoElement {
    crate::controls::action("forget-all", "Forget all\u{2026}", t)
        .flex_none()
        .keys()
        .on_click(cx.listener(|this, _, _, cx| {
            this.confirm_forget_all = true;
            cx.notify();
        }))
        .test_support()
}

/// The line over a tab's list: how long its hosts are kept
/// (`forget_after_days`, Settings → Learning: a number of days or "never").
// practices-allow types: a setting as craked carries it, read here
pub(super) fn kept_line(tab: Tab, display_name: impl std::fmt::Display, forget: &str) -> String {
    match tab {
        Tab::Learned => match forget.parse::<u32>() {
            Ok(1) => "Crake forgets a learned host after a day unused.".into(),
            Ok(days) => format!("Crake forgets a learned host after {days} days unused."),
            Err(_) => "Crake keeps a learned host until you forget it.".into(),
        },
        Tab::Pinned => "Pinned hosts and those you added are kept until you forget them.".into(),
        Tab::Gateway => format!("{display_name}\u{2019}s gateway sent these when it connected."),
        Tab::Short => "Short names are kept until you forget them.".into(),
    }
}
