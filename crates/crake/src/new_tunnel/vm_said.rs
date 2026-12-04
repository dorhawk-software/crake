//! What New tunnel's virtual machine part draws (vm.rs): a host's lines,
//! the answer, and the amber notice for each way ssh turns Crake away,
//! with the command that helps (design/proposals/another-machine-vm.html).

use crate::link::ssh_hosts::SshHost;
use crate::link::ssh_look::{Address, Refusal, Said, System};
use crate::said::said;

use super::*;

/// A host's two lines: its name, and where ssh signs in (in mono), with
/// "on a network of this computer" where it is.
pub(super) fn host_lines(host: &SshHost, muted: gpui_kit::Rgba) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .font_family(fonts::MONO)
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(px(20.))
                .child(host.name.0.clone()),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .text_size(px(13.))
                .line_height(px(19.))
                .text_color(muted)
                .child(div().font_family(fonts::MONO).child(host.reaches.0.clone()))
                .when(host.here, |d| {
                    d.child(
                        div()
                            .whitespace_nowrap()
                            .child("\u{a0}\u{b7} on a network of this computer"),
                    )
                }),
        )
}

/// The open fold's quiet heading, as the protocols' (`.grp`).
pub(super) fn group_heading(text: &'static str, t: &Theme) -> Div {
    div()
        .pl(px(17.))
        .pr(px(14.))
        .pt(px(10.))
        .pb(px(4.))
        .bg(t.surface)
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.muted)
        .child(text)
}

/// The row a status sits in: a 16 px slot for its sign, then its words.
pub(super) fn status_row(ink: gpui_kit::Rgba) -> Div {
    div()
        .mt(px(12.))
        .flex()
        .items_start()
        .gap(px(10.))
        .text_size(px(13.))
        .line_height(px(19.))
        .text_color(ink)
}

/// The machine answered: the check, its system, and what Crake does there.
pub(super) fn found(h: &str, system: &System, t: &Theme) -> Stateful<Div> {
    div()
        .id("ssh-answer")
        .child(
            status_row(t.ink)
                .text_color(t.muted)
                .child(
                    // The check's ink starts 2 px into its box: on the column.
                    div().w(px(16.)).h(px(19.)).ml(px(-2.)).mr(px(2.)).flex().items_center().child(
                        svg()
                            .path("crake/check.svg")
                            .size(px(14.))
                            .text_color(t.muted),
                    ),
                )
                .child(said(&format!("{h} answers: {}.", system.0)).about(h)),
        )
        .child(
            say(t.muted).child(
                said(&format!(
                    "While the tunnel is on, Crake runs its helper on {h} over ssh, copied to ~/.cache/crake-link there once for each version of Crake. It needs no administrator rights. Nothing else on {h} changes, and its VPN client isn\u{2019}t touched."
                ))
                .about(h)
                .about("~/.cache/crake-link"),
            ),
        )
}

/// A refusal's notice, in words: its title, what to do, the command that
/// helps and a line after it.
pub(super) struct Words {
    pub(super) title: String,
    pub(super) body: String,
    pub(super) copy_text: Option<String>,
    pub(super) after_text: Option<&'static str>,
}

/// A refusal only the person can settle, which gets a notice of its own.
pub(super) enum Needs<'a> {
    Key(&'a Said),
    Unknown,
    Changed,
    Closed,
}

impl<'a> Needs<'a> {
    /// What the person can settle, or the line for what only waiting
    /// might (no answer, or ssh's own words).
    pub(super) fn of(refusal: &'a Refusal, h: &str, address: &Address) -> Result<Self, String> {
        match refusal {
            Refusal::Key(said) => Ok(Self::Key(said)),
            Refusal::Unknown => Ok(Self::Unknown),
            Refusal::Changed => Ok(Self::Changed),
            Refusal::Closed => Ok(Self::Closed),
            Refusal::Quiet => Err(format!(
                "{h} ({}) didn\u{2019}t answer in 10 seconds. Start it, or check its address in your ssh settings.",
                address.0
            )),
            Refusal::Other(Said(words)) => Err(format!(
                "ssh couldn\u{2019}t reach {h}: \u{201c}{words}\u{201d}"
            )),
        }
    }
}

/// What Crake says for a refusal that needs the person.
pub(super) fn refused_words(h: &str, known_as: &Address, needs: Needs) -> Words {
    let (title, body, command, after) = match needs {
        Needs::Key(Said(said)) => {
            let ssh_said = said.find("Permission denied").map_or(said.as_str(), |at| &said[at..]);
            let how = if cfg!(windows) {
                format!(
                    " Put your public key (the .pub file in your .ssh folder) in ~/.ssh/authorized_keys on {h}."
                )
            } else {
                format!(" This puts your key there, asking for {h}\u{2019}s password once:")
            };
            (
                format!("ssh couldn\u{2019}t sign in to {h}"),
                format!(
                    "\u{201c}{ssh_said}\u{201d} Crake signs in with your ssh key or agent, never a password.{how}"
                ),
                (!cfg!(windows)).then(|| format!("ssh-copy-id {h}")),
                (!cfg!(windows)).then_some("If it says you have no key, run ssh-keygen first."),
            )
        }
        Needs::Unknown => (
            format!("ssh hasn\u{2019}t met {h} before"),
            "It asks whether to trust it, and Crake leaves that to you. Run this once in a terminal and answer it there:".to_owned(),
            Some(format!("ssh {h}")),
            None,
        ),
        Needs::Changed => (
            format!("{h}\u{2019}s key changed"),
            format!(
                "ssh last saw another key there. If you rebuilt {h}, this makes ssh forget the old key. Crake never does that for you:"
            ),
            Some(format!("ssh-keygen -R {}", known_as.0)),
            None,
        ),
        Needs::Closed => (
            format!("{h} turned ssh away"),
            format!(
                "Usually no ssh server runs there. On Ubuntu or Debian, install it inside {h}:"
            ),
            Some("sudo apt install openssh-server".to_owned()),
            None,
        ),
    };
    Words {
        title,
        body,
        copy_text: command,
        after_text: after,
    }
}

/// The amber notice with the bird's head (DESIGN.md: it needs you,
/// nothing has broken yet) around its words' column.
pub(super) fn notice(column: Div, t: &Theme) -> Stateful<Div> {
    div()
        .id("ssh-answer")
        .mt(px(12.))
        .px(px(14.))
        .py(px(12.))
        .rounded(px(8.))
        .bg(t.warning_soft)
        .border_1()
        .border_color(t.warning_line)
        .flex()
        .gap(px(10.))
        .text_size(px(13.))
        .line_height(px(20.))
        .child(crate::panel::sized_warning_icon(t, px(22.)))
        .child(column)
}

/// A notice's column: its title and body; the caller adds the rest.
pub(super) fn notice_words(words: &Words, h: &str, t: &Theme) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.ink)
                .child(said(&words.title).about(h)),
        )
        .child(
            div()
                .mt(px(2.))
                .text_color(t.muted)
                .child(said(&words.body).about(h)),
        )
}

/// A sentence under the list, quiet.
pub(super) fn say(muted: gpui_kit::Rgba) -> Div {
    div()
        .mt(px(10.))
        .text_size(px(13.))
        .line_height(px(19.))
        .text_color(muted)
}
