//! "See it with": what an example shows. Looking at another value never
//! changes the setting (design/proposals/settings-h.html).
use super::preview::Policy;
use super::*;
use std::time::Duration;

/// One value of a setting that an example can show.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Choice {
    Wait(Duration),
    Both(Policy),
    Private(bool),
    Unknown(bool),
    Hide(bool),
}

impl Choice {
    pub fn word(self) -> String {
        match self {
            Self::Wait(wait) => format!("{} s", wait.as_secs()),
            Self::Both(policy) => policy.word().to_owned(),
            Self::Private(on) | Self::Unknown(on) | Self::Hide(on) => {
                (if on { "On" } else { "Off" }).to_owned()
            }
        }
    }
}

const WAITS: [Choice; 4] = [
    Choice::Wait(Duration::from_secs(1)),
    Choice::Wait(Duration::from_secs(2)),
    // literal: the waits Learning offers
    Choice::Wait(Duration::from_secs(3)),
    // literal: the waits Learning offers
    Choice::Wait(Duration::from_secs(5)),
];

/// The values the examples can be seen with, in the order of the control.
fn choices(key: Titled) -> &'static [Choice] {
    use Choice::{Both, Hide, Private, Unknown};
    match key {
        Titled::DirectWait => &WAITS,
        Titled::TwoAnswer => &[Both(Policy::Ask), Both(Policy::Faster), Both(Policy::First)],
        Titled::KeepPrivate => &[Private(true), Private(false)],
        Titled::FindUnknown => &[Unknown(true), Unknown(false)],
        Titled::HideNames => &[Hide(true), Hide(false)],
        _ => &[],
    }
}

/// The settings the examples follow: the person's, or what they look at.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Shown {
    pub wait: Duration,
    pub both: Policy,
    pub private: bool,
    pub unknown: bool,
    pub hide: bool,
}

impl Shown {
    fn set(&mut self, choice: Choice) {
        match choice {
            Choice::Wait(wait) => self.wait = wait,
            Choice::Both(policy) => self.both = policy,
            Choice::Private(on) => self.private = on,
            Choice::Unknown(on) => self.unknown = on,
            Choice::Hide(on) => self.hide = on,
        }
    }

    fn has(self, choice: Choice) -> bool {
        let mut other = self;
        other.set(choice);
        other == self
    }

    fn word(self, key: Titled) -> String {
        match key {
            Titled::DirectWait => Choice::Wait(self.wait),
            Titled::TwoAnswer => Choice::Both(self.both),
            Titled::KeepPrivate => Choice::Private(self.private),
            Titled::FindUnknown => Choice::Unknown(self.unknown),
            _ => Choice::Hide(self.hide),
        }
        .word()
    }
}

impl Settings {
    fn yours(&self, cx: &gpui_kit::App) -> Shown {
        let model = self.model.read(cx);
        let on = |key| matches!(model.setting(key), "true");
        Shown {
            wait: Duration::from_secs(
                model
                    .setting("probe_wait_secs")
                    .parse()
                    .expect("the wait is a number of seconds"),
            ),
            both: Policy::read(model.setting("both")),
            private: on("keep_private"),
            unknown: on("ask_unknown"),
            hide: cx.global::<Prefs>().hide_hosts,
        }
    }

    pub(super) fn seen_with(&self, cx: &gpui_kit::App) -> Shown {
        let mut shown = self.yours(cx);
        for choice in self.peeks.values() {
            shown.set(*choice);
        }
        shown
    }

    /// The setting itself was changed: its example opens and shows that.
    pub(super) fn follow(&mut self, key: Titled) {
        self.peeks.remove(&key);
        self.hints.insert(key);
    }

    /// Above an example: what it's seen with, and the setting as it is.
    pub(super) fn example_head(&self, key: Titled, t: &Theme, cx: &Context<Self>) -> Div {
        let shown = self.seen_with(cx);
        let yours = self.yours(cx).word(key);
        let looking = shown.word(key) != yours;
        let mut chips = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(examples::note("See it with", t.muted));
        for choice in choices(key) {
            let word = choice.word();
            let id = gpui_kit::ElementId::Name(format!("see:{}:{word}", key.title()).into());
            chips = chips.child(
                examples::chip(id, &word, shown.has(*choice), t)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.transitions.replay(key);
                        this.peeks.insert(key, *choice);
                        cx.notify();
                    }))
                    .test_support(),
            );
        }
        examples::head().child(chips).child(
            examples::note(
                format!("Your setting: {yours}"),
                if looking { t.ink } else { t.muted },
            )
            .ml_auto(),
        )
    }
}
