//! New tunnel, step 1, "A virtual machine" under Machine
//! (design/proposals/another-machine-vm.html, Q, picked by the user on
//! 2026-12-04): the machines the person's ssh settings name, one on this
//! computer's own networks first and the rest folded, or another name
//! typed in. Picking one asks it at once, read-only (`link::ssh_look`):
//! nothing is copied there until the tunnel is on. What ssh says when it
//! turns Crake away has its own sentence each, with the command that
//! helps and Ask again. Tests and demo mode see `sample_hosts` and
//! `sample_look`, never this computer's ssh.

use std::path::Path;
use std::time::Instant;

use crate::link::Host;
use crate::link::ssh_hosts::{Reaches, SshHost};
use crate::link::ssh_look::{Address, Answer, Looked, Refusal, Said, System};
use crate::said::said;

use super::vm_said::{
    Needs, Words, found, group_heading, host_lines, notice, notice_words, refused_words, say,
    status_row,
};
use super::*;

/// The heading over the hosts.
const WHICH: &str = "Which machine ssh reaches";

/// The virtual machine row, chosen or not, and what Crake knows of it.
#[derive(Default)]
pub(super) struct Vm {
    /// The row is chosen (a container isn't).
    pub(super) on: bool,
    /// The person's ssh settings' hosts; None until read.
    hosts: Option<Vec<SshHost>>,
    /// The host picked, or Another name or address.
    pub(super) picked: Option<Pick>,
    /// The hosts not on this computer's networks are shown.
    unfold: bool,
    look: Look,
    /// A command was copied, then.
    copied: Option<Instant>,
    task: Option<Task<()>>,
}

/// What the person picked under "Which machine ssh reaches".
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Pick {
    Host(Host),
    /// Another name or address: the field's.
    Typed,
}

/// Where asking the machine is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Look {
    #[default]
    NotYet,
    Asking(Host, Instant),
    Done(Host, Looked),
}

impl Vm {
    /// A tunnel's machine as its gateway names it (`ssh:<host>`): picked,
    /// and asked again when the window looks.
    pub(super) fn of(host: Host) -> Self {
        Self {
            on: true,
            picked: Some(Pick::Host(host)),
            ..Self::default()
        }
    }

    /// The machine that answered as Linux: the tunnel's gateway can name it.
    pub(super) fn answered(&self) -> Option<&Host> {
        match &self.look {
            Look::Done(host, looked) if matches!(looked.answer, Answer::Linux(_)) => Some(host),
            _ => None,
        }
    }

    /// The machine asked has said what it said.
    pub(super) fn is_done(&self) -> bool {
        matches!(self.look, Look::Done(..))
    }

    /// Why step 1 can't be left yet, the virtual machine chosen.
    pub(super) fn problem(&self) -> Option<String> {
        if self.answered().is_some() {
            return None;
        }
        Some(match &self.look {
            Look::Asking(host, _) => format!("Still asking {}. A moment.", host.0),
            Look::Done(host, _) => format!("Crake needs {} to answer first.", host.0),
            Look::NotYet => "Which machine? Pick the one its VPN client runs in.".to_owned(),
        })
    }
}

/// The hosts tests and demo mode see, never this computer's settings.
fn sample_hosts() -> Vec<SshHost> {
    // literal: the proposal's sample hosts, documentation addresses
    // practices-allow types: demo rows, as ssh -G would resolve them
    let host = |name: &str, reaches: &str, here| SshHost {
        name: Host(name.into()),
        reaches: Reaches(reaches.into()),
        address: reaches.rsplit('@').next().and_then(|a| a.parse().ok()),
        here,
    };
    vec![
        host("acme-box", "dev@192.0.2.11", true),
        host("build-01", "ci@198.51.100.20", false),
        host("build-02", "ci@198.51.100.21", false),
        host("bastion", "admin@bastion.acme.example", false),
        host("staging", "deploy@203.0.113.12", false),
        host("nas", "203.0.113.40", false),
    ]
}

/// What a sample host answers in tests and demo mode: each of ssh's ways
/// once (the proposal's states).
fn sample_look(host: &Host) -> Looked {
    let found = sample_hosts().into_iter().find(|h| h.name == *host);
    let address = Address(
        found
            .as_ref()
            .and_then(|h| h.address)
            .map_or_else(|| host.0.clone(), |a| a.to_string()),
    );
    let system = |s: &str| System(s.into());
    let answer = match host.0.as_str() {
        // literal: the proposal's sample states, one per host
        // practices-allow types: the proposal's sample hosts, one state each
        "build-01" => Answer::Refused(Refusal::Key(Said(
            "ci@198.51.100.20: Permission denied (publickey).".into(),
        ))),
        // practices-allow types: the proposal's sample hosts, one state each
        "build-02" => Answer::Refused(Refusal::Unknown),
        // practices-allow types: the proposal's sample hosts, one state each
        "bastion" => Answer::Refused(Refusal::Changed),
        // practices-allow types: the proposal's sample hosts, one state each
        "staging" => Answer::Refused(Refusal::Closed),
        // practices-allow types: the proposal's sample hosts, one state each
        "nas" => Answer::Refused(Refusal::Quiet),
        // practices-allow types: the proposal's sample hosts, one state each
        "mac-mini" => Answer::NotLinux(system("macOS")),
        _ => Answer::Linux(system("Ubuntu 24.04")),
    };
    Looked {
        known_as: address.clone(),
        address,
        answer,
    }
}

/// Tests and demo mode never ask this computer's ssh.
fn pretend() -> bool {
    cfg!(test) || std::env::var_os("CRAKE_DEMO").is_some()
}

impl NewTunnel {
    /// "A virtual machine", the Machine block's last row.
    pub(super) fn vm_row(
        &self,
        place: Place,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        choice(
            "machine-vm",
            self.machines.vm.on,
            place,
            "A virtual machine",
            "A Linux one, reached over ssh. Its VPN client runs there.",
            None,
            t,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.machines.chosen = None;
            this.machines.vm.on = true;
            this.problem = None;
            this.read_ssh_hosts(cx);
            cx.notify();
        }))
        .test_support()
    }

    /// Read the person's ssh settings once, without holding the window up;
    /// a machine picked before (editing) is asked again.
    pub(super) fn read_ssh_hosts(&mut self, cx: &mut Context<Self>) {
        if let Some(Pick::Host(host)) = self.machines.vm.picked.clone()
            && self.machines.vm.look == Look::NotYet
        {
            self.look_at(host, cx);
        }
        if self.machines.vm.hosts.is_some() {
            return;
        }
        self.machines.vm.hosts = Some(Vec::new());
        cx.spawn(async move |this, cx| {
            let hosts = cx
                .background_executor()
                .spawn(async move {
                    if pretend() {
                        sample_hosts()
                    } else {
                        crate::link::ssh_hosts::read(Path::new("ssh"))
                    }
                })
                .await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                this.machines.vm.hosts = Some(hosts);
                cx.notify();
            });
        })
        .detach();
    }

    /// Ask `host` what it runs, read-only.
    fn look_at(&mut self, host: Host, cx: &mut Context<Self>) {
        self.machines.vm.look = Look::Asking(host.clone(), Instant::now());
        self.problem = None;
        self.machines.vm.task = Some(cx.spawn(async move |this, cx| {
            let asked = host.clone();
            let looked = cx
                .background_executor()
                .spawn(async move {
                    if pretend() {
                        sample_look(&asked)
                    } else {
                        crate::link::ssh_look::look(Path::new("ssh"), &asked)
                    }
                })
                .await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                this.machines.vm.look = Look::Done(host, looked);
                this.machines.vm.task = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// Enter in Another name or address: ask what was typed.
    pub(super) fn look_at_typed(&mut self, cx: &mut Context<Self>) {
        let typed = self
            .machine_fields
            .ssh_host
            .read(cx)
            .value()
            .trim()
            .to_owned();
        if !typed.is_empty() {
            self.look_at(Host(typed), cx);
        }
    }

    /// Which machine ssh reaches: the hosts, Another, and what the one
    /// picked said.
    pub(super) fn ssh_part(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let Some(hosts) = &self.machines.vm.hosts else {
            return div();
        };
        let part = div().mt(px(18.));
        if hosts.is_empty() {
            return part
                .child(label(WHICH))
                .child(field(&self.machine_fields.ssh_host, true, t))
                .child(say(t.muted).child(
                    "Your ssh settings name no machines, so type its name or user@address. Crake asks it when you press Enter.",
                ))
                .children(self.ssh_status(t, cx));
        }
        let typed = self.machines.vm.picked == Some(Pick::Typed);
        part.child(label(WHICH))
            .child(self.ssh_hosts_block(hosts, t, cx))
            .when(typed, |d| {
                d.child(
                    div()
                        .mt(px(8.))
                        .child(field(&self.machine_fields.ssh_host, true, t)),
                )
                .child(say(t.muted).child("Crake asks it when you press Enter."))
            })
            .children(self.ssh_status(t, cx))
    }

    /// The hosts on this computer's networks, the rest folded, Another.
    fn ssh_hosts_block(&self, hosts: &[SshHost], t: &Theme, cx: &mut Context<Self>) -> Div {
        let (here, rest): (Vec<&SshHost>, Vec<&SshHost>) = hosts.iter().partition(|h| h.here);
        // A host picked among the folded ones (editing) shows unfolded.
        let unfold = self.machines.vm.unfold
            || rest
                .iter()
                .any(|h| self.machines.vm.picked == Some(Pick::Host(h.name.clone())));
        let label = if here.is_empty() {
            "Hosts in your ssh settings"
        } else {
            "Other hosts in your ssh settings"
        };
        let mut rows = block();
        for (i, host) in here.iter().enumerate() {
            let place = if i == 0 { Place::Top } else { Place::Middle };
            rows = rows.child(self.ssh_host_row(host, place, t, cx));
        }
        if unfold {
            rows =
                rows.child(group_heading(label, t).when(here.is_empty(), |d| d.rounded_t(px(8.))));
            for host in rest {
                rows = rows.child(self.ssh_host_row(host, Place::Middle, t, cx));
            }
        } else if !rest.is_empty() {
            let place = if here.is_empty() {
                Place::Top
            } else {
                Place::Middle
            };
            rows = rows.child(
                place
                    .round(fold(
                        "ssh-hosts-more",
                        false,
                        label,
                        format!("{} more", rest.len()),
                        t,
                    ))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.machines.vm.unfold = true;
                        cx.notify();
                    }))
                    .test_support(),
            );
        }
        rows.child(self.another_row(t, cx))
    }

    /// Another name or address: the field for it opens under the list.
    fn another_row(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let typed = self.machines.vm.picked == Some(Pick::Typed);
        choice(
            "ssh-host-other",
            typed,
            Place::Bottom,
            "Another name or address",
            "For a machine your ssh settings don\u{2019}t name.",
            None,
            t,
        )
        .on_click(cx.listener(|this, _, window, cx| {
            this.machines.vm.picked = Some(Pick::Typed);
            this.machine_fields
                .ssh_host
                .update(cx, |f, cx| f.focus(window, cx));
            cx.notify();
        }))
        .test_support()
    }

    /// One host: its name, and where ssh signs in.
    fn ssh_host_row(
        &self,
        host: &SshHost,
        place: Place,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.machines.vm.picked == Some(Pick::Host(host.name.clone()));
        let name = host.name.clone();
        place
            .round(
                div()
                    .id(gpui_kit::SharedString::from(format!(
                        "ssh-host-{}",
                        host.name.0
                    )))
                    .py(px(11.))
                    .px(px(14.))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .bg(if selected { t.accent_soft } else { t.surface })
                    .cursor_pointer()
                    .child(widgets::radio(selected, t))
                    .child(host_lines(host, t.muted)),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.machines.vm.picked = Some(Pick::Host(name.clone()));
                this.look_at(name.clone(), cx);
            }))
            .test_support()
    }

    /// Under the list: asking, the answer, or why ssh couldn't ask.
    fn ssh_status(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        match &self.machines.vm.look {
            Look::NotYet => None,
            Look::Asking(host, since) => Some(
                status_row(t.ink)
                    .child(crate::head::under_way(t.ink, *since))
                    .child(said(&format!("Asking {} over ssh\u{2026}", host.0)).about(&host.0))
                    .into_any_element(),
            ),
            Look::Done(host, looked) => Some(self.answer_said(host, looked, t, cx)),
        }
    }

    /// What the machine answered, or the notice for why ssh couldn't ask.
    fn answer_said(
        &self,
        host: &Host,
        looked: &Looked,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let h = &host.0;
        match &looked.answer {
            Answer::Linux(system) => found(h, system, t).test_support().into_any_element(),
            Answer::NotLinux(system) => div()
                .id("ssh-answer")
                .mt(px(12.))
                .text_size(px(13.))
                .line_height(px(19.))
                .child(
                    said(&format!(
                        "{h} runs {}. Crake\u{2019}s helper needs Linux there, for now.",
                        system.0
                    ))
                    .about(h),
                )
                .test_support()
                .into_any_element(),
            Answer::Refused(refusal) => match Needs::of(refusal, h, &looked.address) {
                Ok(needs) => self
                    .refusal_notice(refused_words(h, &looked.known_as, needs), host, t, cx)
                    .into_any_element(),
                Err(line) => self.try_again_line(&line, host, t, cx).into_any_element(),
            },
        }
    }

    /// A line that says what didn't happen, and Ask again beside it.
    fn try_again_line(
        &self,
        text: &str,
        host: &Host,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id("ssh-answer")
            .mt(px(12.))
            .flex()
            .items_center()
            .gap(px(12.))
            .text_size(px(13.))
            .line_height(px(19.))
            .child(div().flex_1().min_w_0().child(said(text).about(&host.0)))
            .child(self.ask_again(host, t, cx))
            .test_support()
    }

    /// Ask again, for the machine asked last.
    fn ask_again(&self, host: &Host, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let host = host.clone();
        quiet("ssh-ask-again", "Ask again", px(30.), t)
            .on_click(cx.listener(move |this, _, _, cx| this.look_at(host.clone(), cx)))
            .test_support()
    }

    /// The amber notice for a refusal that needs the person: what
    /// happened, the command that helps, and Ask again.
    fn refusal_notice(
        &self,
        words: Words,
        host: &Host,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let copied = self
            .machines
            .vm
            .copied
            .is_some_and(|c| c.elapsed() < super::ipsec::COPIED_FOR);
        let command = words.copy_text.clone();
        let line = command.map(|command| {
            let shown = command.clone();
            let button =
                copy_button("ssh-copy", copied, t).on_click(cx.listener(move |this, _, _, cx| {
                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(command.clone()));
                    this.machines.vm.copied = Some(Instant::now());
                    show_copied_until_it_fades(cx);
                }));
            copy_line(&shown, button.test_support(), t.panel)
        });
        let column = notice_words(&words, &host.0, t)
            .children(line)
            .when_some(words.after_text, |d, after| {
                d.child(
                    div()
                        .mt(px(6.))
                        .text_color(t.muted)
                        .child(said(after).about("ssh-keygen")),
                )
            })
            .child(div().mt(px(10.)).flex().child(self.ask_again(host, t, cx)));
        notice(column, t).test_support()
    }
}
