//! The settings' names, and the "?" that explains one in its row.

use crake_proto::setting_names::Setting;

use super::*;

/// A setting as its row names it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub(super) enum Titled {
    Bird,
    RoutesAHost,
    DirectWait,
    TwoAnswer,
    ForgetUnused,
    TunnelNames,
    KeepPrivate,
    FindUnknown,
    KeepLog,
    HideNames,
    StartAtLogin,
    LeftOn,
    NewVersion,
    Never,
    Appearance,
    ClearLog,
}

impl Titled {
    /// Every one of them.
    const ALL: [Self; 16] = [
        Self::Bird,
        Self::RoutesAHost,
        Self::DirectWait,
        Self::TwoAnswer,
        Self::ForgetUnused,
        Self::TunnelNames,
        Self::KeepPrivate,
        Self::FindUnknown,
        Self::KeepLog,
        Self::HideNames,
        Self::StartAtLogin,
        Self::LeftOn,
        Self::NewVersion,
        Self::Never,
        Self::Appearance,
        Self::ClearLog,
    ];

    /// The one so named (`CRAKE_HINT`).
    pub(super) fn named(title: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.title() == title)
    }

    // practices-allow simple: an enum's names, an arm each
    pub(super) const fn title(self) -> &'static str {
        match self {
            Self::Bird => tray_row::TITLE,
            Self::RoutesAHost => "When Crake routes a host",
            Self::DirectWait => Setting::DirectWait.name(),
            Self::TwoAnswer => Setting::TwoAnswer.name(),
            Self::ForgetUnused => Setting::ForgetUnused.name(),
            Self::TunnelNames => "Ask a tunnel\u{2019}s DNS for these names",
            Self::KeepPrivate => Setting::KeepPrivate.name(),
            Self::FindUnknown => Setting::FindUnknown.name(),
            Self::KeepLog => Setting::KeepLog.name(),
            Self::HideNames => "Hide names and addresses when sharing",
            Self::StartAtLogin => "Start when you log in",
            Self::LeftOn => "Switch on the tunnels you left on",
            Self::NewVersion => "Tell me when there\u{2019}s a new version",
            Self::Never => Setting::Never.name(),
            Self::Appearance => "Appearance",
            Self::ClearLog => "Clear the log",
        }
    }

    /// What a setting means, in plain words with an example: shown from the
    /// "?" next to its name. Only where the card says more than the line under
    /// the title (design/proposals/audit-2026-10-17.html, 7): a "?" on every
    /// row marked nothing. Paragraphs are separated by a blank line.
    // practices-allow simple: an enum's texts, an arm each
    pub(super) fn help(self) -> Option<&'static str> {
        Some(match self {
            Self::Bird => tray_row::HELP.as_str(),
            Self::RoutesAHost => {
                "Each time Crake decides something needs a VPN, it can tell you.\n\nMoving hosts, Undo and Redo are temporarily unavailable."
            }
            Self::DirectWait => {
                "When you open something, Crake first tries it the normal way, without a VPN. If nothing answers in this time, it tries your VPNs.\n\nExample: with 3 s, a company server that stays silent for 3 seconds gets tried through ACME.\n\nShorter: things open sooner. Longer: slow public sites are less likely to end up in a VPN by mistake."
            }
            Self::TwoAnswer => {
                "Sometimes two VPNs can both reach the same thing.\n\nAsk me: Crake uses the first in the list and asks whether you'd rather use the other.\nFaster: whichever answered first.\nFirst in order: always the one higher in the list."
            }
            Self::ForgetUnused => {
                "Crake remembers what needs a VPN. If you don't use something for this long, Crake forgets it, and next time tries it the normal way first.\n\nExample: with 7 days, a server you used for one project is forgotten a week later."
            }
            Self::TunnelNames => {
                "DNS is the internet's phone book: it turns a name like wiki.acme.internal into an address.\n\nYour VPNs bring their own phone book for company names. Names ending like these are looked up in that VPN's book.\n\nCrake routes addresses. Another name on the same address goes through too."
            }
            Self::KeepPrivate => {
                "When a VPN is off, your internet provider doesn't get to see your company's internal names.\n\nExample: with ACME off, looking up git.acme.internal simply fails at once instead of asking your provider."
            }
            Self::FindUnknown => {
                "If the normal phone book says a name doesn't exist, Crake asks your VPNs\u{2019} phone books, one after another in your order, and stops at the first that knows it. With one VPN, only that one is asked. The VPNs it asks see the name, a mistyped one too.\n\nIt also asks a company's own phone book about the company's public names, in case there's an inside address. Example: portal.acme.example works from inside ACME only.\n\nOff, a name only a VPN knows, and that isn't in the list above, fails as if it didn't exist, even while that VPN is connected."
            }
            Self::KeepLog => {
                "Crake notes every decision: what went through which VPN, and why. This is how long it keeps those notes. They stay on this computer."
            }
            Self::HideNames => {
                "\u{201c}Copy for helpdesk\u{201d} copies a summary you can send to your IT helpdesk, and a report (Diagnostics) saves a fuller one as a file. With this on, the names and addresses of the servers you reached become \u{201c}a host\u{201d}: you share which VPN and how fast, not where you went. A report keeps this computer's own addresses, its VPNs' and its router's, or its routes would say nothing."
            }
            Self::Never => {
                "Use *.example for one part of a name, or **.example for any depth, including example itself."
            }
            Self::StartAtLogin
            | Self::LeftOn
            | Self::NewVersion
            | Self::Appearance
            | Self::ClearLog => return None,
        })
    }
}

/// The choices of "When two tunnels answer", as its card names them.
pub(super) const LEADS: [&str; 3] = ["Ask me:", "Faster:", "First in order:"];

/// A line of a "?" card: the choice it explains stands out, as the menu
/// names it.
fn help_line(line: &str) -> impl IntoElement {
    let lead = LEADS.into_iter().find(|choice| line.starts_with(choice));
    div().child(crate::said::said(line).lead(lead.unwrap_or_default()))
}

impl Settings {
    /// A setting's name, with a "?" that explains it in plain words and an
    /// example: pressed, it opens in the row (the identity pass; until
    /// 2026-11-30 a floating card that covered the next setting).
    pub(super) fn title(&self, setting: Titled, t: &Theme, cx: &Context<Self>) -> Title {
        let row = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .line_height(px(22.))
            .text_size(px(15.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(setting.title())
            .when(setting == Titled::Bird, |r| {
                r.child(tray_row::title_badge())
            });
        let Some(text) = setting.help() else {
            return Title {
                line: row,
                card: None,
            };
        };
        let open = self.hints.contains(&setting);
        let body = self
            .illustration(setting, t, cx)
            .unwrap_or_else(|| help_card(setting, text, t));
        let card = Some(div().child(super::reveal::Reveal {
            id: format!("example:{}", setting.title()).into(),
            open,
            body: body.opacity(self.transitions.fade(setting)),
        }));
        Title {
            line: row.child(self.question(setting, t, cx)),
            card,
        }
    }

    /// The "?" that opens the setting's card.
    fn question(&self, setting: Titled, t: &Theme, cx: &Context<Self>) -> impl IntoElement {
        let open = self.hints.contains(&setting);
        div().flex_none().child(
            div()
                .id(setting.title())
                .size(px(22.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .bg(if open { t.accent_soft } else { t.surface })
                .cursor_pointer()
                .text_color(if open { t.accent } else { t.muted })
                .child("?")
                .keys()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !this.hints.remove(&setting) {
                        this.hints.insert(setting);
                    }
                    cx.notify();
                }))
                .test_support(),
        )
    }
}

/// What the "?" opened.
fn help_card(setting: Titled, text: &str, t: &Theme) -> Div {
    let mut card = div()
        .mt(px(12.))
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .rounded(px(8.))
        .bg(t.surface)
        .text_size(px(13.))
        .line_height(px(19.))
        .text_color(t.ink);
    for (i, para) in text.split("\n\n").enumerate() {
        card = card.child(div().children(para.lines().map(help_line)));
        // The bird's looks, after what it's for.
        if i == 0 && setting == Titled::Bird {
            card = card.child(tray_row::legend(t));
        }
    }
    card
}
