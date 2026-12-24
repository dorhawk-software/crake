//! The browser handoff and the three steps that surround it.
use super::*;
impl SignIn {
    pub(super) fn progress(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let display = &self.spec.display;
        let mut card = div().flex().flex_col();
        let mut actions = buttons();
        let mut handoff = None;
        if let Stage::Browser { url, browser } = &self.stage {
            card = card
                .child(title(format!("Sign in to {display} in {browser}")))
                .child(para(
                    "Finish in the tab Crake opened. This window updates by itself.".into(),
                    t.ink,
                ));
            handoff = Some(waiting(
                browser,
                crake_proto::link::page::Page::read(url).ok().as_ref(),
            ));
            let (label, look) = if self.opening {
                ("Opening the page…", Look::Opening)
            } else {
                ("Open the page again", Look::Quiet)
            };
            actions = actions.child(
                button("open-again", label, look, t)
                    .when(!self.opening, |b| {
                        b.keys()
                            .on_click(cx.listener(|this, _, _, cx| this.reopen(cx)))
                    })
                    .test_support(),
            );
        } else {
            card = card.child(title(match self.stage {
                Stage::Reaching => format!("Reaching {display}"),
                Stage::Connecting => format!("Connecting to {display}"),
                Stage::Up => format!("{display} is connected"),
                _ => format!("Signing in to {display}"),
            }));
        }
        let (id, label) = if self.stage == Stage::Up {
            ("close", "Close")
        } else {
            ("cancel", "Don’t connect")
        };
        card.child(steps(self.stage.step(), None, handoff, &self.spec, t))
            .child(
                actions.child(
                    button(id, label, Look::Quiet, t)
                        .keys()
                        .on_click(cx.listener(|this, _, _, cx| this.cancel(cx)))
                        .test_support(),
                ),
            )
    }
}
