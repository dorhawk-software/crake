//! Settings, General: appearance, notifications, the bird, start at login.

use super::*;
use crate::prefs::Notify;

/// A switch that doesn't apply right now: only it is dimmed, its row's
/// words are muted (the Settings board; until 2026-12-01 the whole row was
/// dimmed to 0.6, which took the words under the muted ink's contrast).
const DIMMED: f32 = 0.5;

/// What the new-version row says Crake asks, and of whom: where Crake
/// downloads a new version itself, GitHub sees that too
/// (design/proposals/update-notification.html).
const fn versions_said() -> &'static str {
    match crate::update::How::here() {
        crate::update::How::Page => {
            "Once a day Crake asks dorhawk.software which version is the newest."
        }
        crate::update::How::Installs | crate::update::How::Panel => {
            "Once a day Crake asks dorhawk.software which version is the newest. A new one \
             downloads from GitHub, which sees this computer\u{2019}s address."
        }
    }
}

pub(super) fn version_check_available() -> bool {
    !crate::versions::updated_elsewhere(&std::env::current_exe().unwrap_or_default(), |p| {
        std::path::Path::new(p).exists()
    })
}

impl Settings {
    pub(super) fn general(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let prefs = cx.global::<Prefs>().clone();
        let starts = crate::autostart::enabled();
        let mut left_on = self.title(Titled::LeftOn, t, cx);
        if !starts {
            left_on.line = left_on.line.text_color(t.muted);
        }
        // Only where nothing else updates Crake (a package manager does).
        let asks = version_check_available();
        let notify = select(
            self,
            "notify",
            px(226.),
            &[
                (Notify::Nothing.word(), "Say nothing"),
                (Notify::Quiet.word(), "Quiet notification"),
                (
                    Notify::Crex.word(),
                    // practices-allow copy: the escape is an opening quote; the next word is "crex"
                    "Notification and a \u{201c}crex crex\u{201d}",
                ),
                (Notify::Discreet.word(), "Hide names in notifications"),
            ],
            prefs.notify.word(),
            t,
            cx,
            |_, value, cx| Self::pref(cx, |p| p.notify = value.into()),
        );
        let appearance = select(
            self,
            "appearance",
            px(158.),
            &[
                ("system", "Follow the system"),
                ("light", "Light"),
                ("dark", "Dark"),
            ],
            &prefs.appearance,
            t,
            cx,
            |_, value, cx| {
                Self::pref(cx, |p| p.appearance = value);
                Theme::current(cx).sync_components(cx);
                cx.refresh_windows();
            },
        );
        div().child(
            group()
                .child(row(
                    self.title(Titled::StartAtLogin, t, cx),
                    Some("The bird is there when you need it."),
                    toggle("startup", starts, t)
                        .map(|b| self.focus_match(Titled::StartAtLogin, b))
                        .when(!starts, |b| self.focus_match(Titled::LeftOn, b))
                        .keys()
                        .on_click(cx.listener(move |_, _, _, cx| {
                            crate::autostart::set(!starts);
                            cx.notify();
                        }))
                        .test_support(),
                    false,
                    t,
                ))
                // Only means something when Crake starts at login.
                .child(
                    div().border_t_1().border_color(t.line).child(row(
                        left_on,
                        Some(if starts {
                            "Some may ask you to sign in."
                        } else {
                            "Turn on Start when you log in first."
                        }),
                        toggle("reconnect", starts && prefs.reconnect, t)
                            .when(starts, |b| self.focus_match(Titled::LeftOn, b))
                            .when(!starts, |sw| sw.opacity(DIMMED).cursor_default())
                            .when(starts, |sw| {
                                sw.keys().on_click(cx.listener(move |_, _, _, cx| {
                                    Self::pref(cx, |p| p.reconnect = !prefs.reconnect);
                                }))
                            }),
                        false,
                        t,
                    )),
                )
                .child(self.bird_row(prefs.show_bird, t, cx))
                .child(row(
                    self.title(Titled::RoutesAHost, t, cx),
                    Some("Moving hosts, Undo and Redo are temporarily unavailable."),
                    notify,
                    true,
                    t,
                ))
                .when(asks, |g| {
                    g.child(row(
                        self.title(Titled::NewVersion, t, cx),
                        Some(versions_said()),
                        toggle("versions", prefs.check_versions, t)
                            .map(|b| self.focus_match(Titled::NewVersion, b))
                            .keys()
                            .on_click(cx.listener(move |_, _, _, cx| {
                                Self::pref(cx, |p| p.check_versions = !prefs.check_versions);
                            }))
                            .test_support(),
                        true,
                        t,
                    ))
                })
                .child(row(
                    self.title(Titled::Appearance, t, cx),
                    None,
                    appearance,
                    true,
                    t,
                )),
        )
    }
}
