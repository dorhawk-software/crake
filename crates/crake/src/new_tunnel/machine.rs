//! New tunnel, step 1, "Another machine" (design/proposals/
//! another-machine.html, decided A and C): last in the protocol list
//! under "Connected by another program"; chosen, the gateway's field
//! leaves and Machine takes its place, the containers the person's Docker
//! knows, then "A virtual machine" (vm.rs). Crake puts its own container
//! beside the one chosen when the tunnel is added (C).

use std::time::Duration;

use crate::link::ContainerName;
use crate::link::containers::{Found, Trouble};
use crate::said::said;

use super::*;

/// The protocol id of a tunnel that is another machine (craked's).
pub(super) const LINK: &str = "link";

/// While Docker isn't running, it's asked again this often, so its
/// containers appear once it starts ("Start it and they appear here").
const LOOK_AGAIN: Duration = Duration::from_secs(3);

/// What Docker said, the container chosen, and whether those that
/// usually can't hold a VPN are shown.
#[derive(Default)]
pub(super) struct Machines {
    looked: Option<Result<Vec<Found>, Trouble>>,
    pub(super) chosen: Option<ContainerName>,
    /// "A virtual machine", chosen or not.
    pub(super) vm: super::vm::Vm,
    all: bool,
    looking: Option<Task<()>>,
}

impl Machines {
    /// A tunnel's machine as its gateway names it (`container:<name>`).
    // practices-allow types: the tunnel's gateway as craked's API carries it
    pub(super) fn of(gateway: &str) -> Self {
        match crate::link::Place::read(gateway) {
            Ok(crate::link::Place::Container(c)) => Self {
                chosen: Some(c.name),
                ..Self::default()
            },
            Ok(crate::link::Place::Ssh(ssh)) => Self {
                vm: super::vm::Vm::of(ssh.host),
                ..Self::default()
            },
            Err(_) => Self::default(),
        }
    }

    /// The gateway craked keeps for the chosen container, or the machine
    /// that answered over ssh.
    pub(super) fn gateway(&self) -> String {
        match self.vm.answered() {
            Some(host) if self.vm.on => format!("ssh:{}", host.0),
            _ => format!("container:{}", self.chosen().0),
        }
    }

    /// Why step 1 can't be left yet: no machine chosen, or the virtual
    /// machine hasn't answered.
    pub(super) fn problem(&self) -> Option<String> {
        if self.vm.on {
            return self.vm.problem();
        }
        self.chosen
            .is_none()
            .then(|| "Which container? Choose the one its VPN client runs in.".to_owned())
    }

    /// The container chosen: step 1 isn't left without one.
    fn chosen(&self) -> &ContainerName {
        self.chosen
            .as_ref()
            .expect("step 1 isn\u{2019}t left without a container")
    }

    fn found(&self) -> &[Found] {
        match &self.looked {
            Some(Ok(found)) => found,
            _ => &[],
        }
    }
}

/// The machine demo mode shows: the one CRAKE_SHOW names after the
/// protocol (`newtunnel:1:link:ssh:acme-box`), or the prototype's own,
/// acme-vpn.
// practices-allow types: CRAKE_SHOW, as the environment carries it
pub(super) fn shown(show: Option<&str>) -> String {
    show.and_then(|v| v.split_once(":link:").map(|(_, machine)| machine))
        .unwrap_or("container:acme-vpn")
        .to_owned()
}

/// The containers tests and demo mode see, never this computer's: one
/// running, one stopped (both able to hold a VPN), and one that usually
/// can't (the prototype's).
fn sample() -> Vec<Found> {
    // practices-allow types: demo rows, as docker inspect would say them
    let found = |name: &str, image: &str, running, can_hold| Found {
        name: ContainerName(name.into()),
        image: crate::link::containers::Image(image.into()),
        running,
        can_hold,
    };
    vec![
        found("acme-vpn", "forticlient-acme:7.4", true, true),
        found("postgres", "postgres:17", true, false),
        found("nordbank-vpn", "nordbank-vpn:2", false, true),
    ]
}

impl NewTunnel {
    /// Another machine is the protocol chosen.
    pub(super) fn is_link(&self) -> bool {
        // practices-allow types: New tunnel's protocol is craked's word, as the window holds it
        self.protocol == LINK
    }

    /// "Another machine", as a protocol's row.
    pub(super) fn machine_card(
        &self,
        place: Place,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        choice(
            "protocol-link",
            self.is_link(),
            place,
            "Another machine",
            "A container or a virtual machine with its own VPN client.",
            None,
            t,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.protocol = LINK;
            this.protocols_open = false;
            // Everything isn't offered for it (step 3).
            // practices-allow types: New tunnel's mode is craked's word, as the window holds it
            if this.mode == "full" {
                this.mode = "learn";
            }
            this.look_for_machines(cx);
            cx.notify();
        }))
        .test_support()
    }

    /// The heading the row stands under, after the Beta protocols.
    pub(super) fn machine_heading(t: &Theme) -> Div {
        div()
            .pl(px(17.))
            .pr(px(14.))
            .pt(px(10.))
            .pb(px(4.))
            .bg(t.surface)
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(t.muted)
            .child("Connected by another program")
    }

    /// Ask Docker for its containers, without holding the window up;
    /// again while it isn't running.
    pub(super) fn look_for_machines(&mut self, cx: &mut Context<Self>) {
        if self.machines.looking.is_some() {
            return;
        }
        let shown = std::env::var_os("CRAKE_DEMO").is_some();
        self.machines.looking = Some(cx.spawn(async move |this, cx| {
            loop {
                let looked = cx
                    .background_executor()
                    .spawn(async move {
                        if cfg!(test) || shown {
                            Ok(sample())
                        } else {
                            crate::link::containers::look()
                        }
                    })
                    .await;
                let again = looked == Err(Trouble::Off);
                let Ok(on) = this.update(cx, |this: &mut Self, cx| {
                    this.machines.looked = Some(looked);
                    cx.notify();
                    this.is_link()
                }) else {
                    return;
                };
                if !(again && on) {
                    break;
                }
                cx.background_executor().timer(LOOK_AGAIN).await;
            }
            let _ = this.update(cx, |this: &mut Self, _| this.machines.looking = None);
        }));
    }

    /// Machine: the containers, what Crake does with the one chosen, and
    /// why there are none.
    pub(super) fn machine_part(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let shown: Vec<&Found> = self
            .machines
            .found()
            .iter()
            .filter(|c| c.can_hold || self.machines.all)
            .collect();
        let hidden = self.machines.found().iter().any(|c| !c.can_hold);
        let mut rows = block();
        let count = shown.len() + 1;
        for (i, found) in shown.iter().enumerate() {
            rows = rows.child(self.machine_row(found, Place::of(i, count), t, cx));
        }
        let vm_place = if shown.is_empty() {
            Place::Only
        } else {
            Place::Bottom
        };
        rows = rows.child(self.vm_row(vm_place, t, cx));
        let part = div().mt(px(18.)).child(label("Machine")).child(rows);
        if self.machines.vm.on {
            return part.child(self.ssh_part(t, cx));
        }
        let said_here = match &self.machines.looked {
            Some(Err(trouble)) => Some(trouble_said(*trouble).to_owned()),
            Some(Ok(found)) if found.is_empty() => Some(
                "Docker has no containers here yet. Your VPN client\u{2019}s appears once it\u{2019}s made."
                    .to_owned(),
            ),
            None | Some(Ok(_)) => None,
        };
        if let Some(text) = said_here {
            return part.child(say(t.muted).child(text));
        }
        part.children(self.chosen_said(t.muted))
            .child(crate::motion::comes(
                "show-all",
                hidden,
                self.show_all_line(t.muted, cx),
            ))
    }

    /// What Crake does with the container chosen (C).
    fn chosen_said(&self, muted: gpui_kit::Rgba) -> Option<Div> {
        let chosen = self.chosen_found()?;
        let name = &chosen.name.0;
        let helper = chosen.name.helper().0;
        let runs = if chosen.running {
            "When you add the tunnel".to_owned()
        } else {
            format!("Once {name} runs")
        };
        Some(
            say(muted).child(
                said(&format!(
                    "{runs}, Crake puts a container of its own beside {name}: {helper}. {name} isn\u{2019}t changed, and removing the tunnel removes Crake\u{2019}s container."
                ))
                .about(name)
                .about(&helper),
            ),
        )
    }

    /// The container chosen, as Docker knows it now.
    fn chosen_found(&self) -> Option<&Found> {
        let chosen = self.machines.chosen.as_ref()?;
        self.machines.found().iter().find(|c| c.name == *chosen)
    }

    /// One container's row: its name, whether it runs and its image, or
    /// that it usually can't hold a VPN.
    fn machine_row(
        &self,
        found: &Found,
        place: Place,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.machines.chosen.as_ref() == Some(&found.name);
        let row = div()
            .id(gpui_kit::SharedString::from(format!(
                "machine-{}",
                found.name.0
            )))
            .py(px(11.))
            .px(px(14.))
            .flex()
            .items_center()
            .gap(px(12.))
            .bg(if selected { t.accent_soft } else { t.surface })
            .cursor_pointer()
            .child(widgets::radio(selected, t))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .font_family(fonts::MONO)
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(px(20.))
                            .child(found.name.0.clone()),
                    )
                    .child(
                        machine_sub(found)
                            .text_size(px(13.))
                            .line_height(px(19.))
                            .text_color(t.muted),
                    ),
            );
        let name = found.name.clone();
        place
            .round(row)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.machines.chosen = Some(name.clone());
                this.machines.vm.on = false;
                this.problem = None;
                cx.notify();
            }))
            .test_support()
    }

    /// "Containers that usually can't hold a VPN are left out. Show them",
    /// or the way to hide them again.
    fn show_all_line(&self, muted: gpui_kit::Rgba, cx: &mut Context<Self>) -> Div {
        let link = |text: &'static str| {
            div()
                .id("machines-all")
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(muted)
                .underline()
                .cursor_pointer()
                .child(text)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.machines.all = !this.machines.all;
                    cx.notify();
                }))
                .test_support()
        };
        let line = div()
            .mt(px(10.))
            .flex()
            .flex_wrap()
            .gap(px(4.))
            .text_size(px(13.))
            .line_height(px(19.))
            .text_color(muted);
        if self.machines.all {
            line.child(link("Hide containers that usually can\u{2019}t hold a VPN"))
        } else {
            line.child("Containers that usually can\u{2019}t hold a VPN are left out.")
                .child(link("Show them"))
        }
    }
}

/// Another machine's text fields: the ssh host typed in (asked on
/// Enter), and the command that signs a container's client in (decided I).
pub(super) struct Fields {
    pub(super) ssh_host: Entity<InputState>,
    pub(super) command: Entity<InputState>,
    /// Enter in the host's field asks that machine.
    _on_enter: Subscription,
}

impl Fields {
    /// Both, the command as the tunnel keeps it.
    pub(super) fn new(
        // practices-allow types: the command as the tunnel keeps it
        command: String,
        window: &mut Window,
        cx: &mut Context<NewTunnel>,
    ) -> Self {
        let ssh_host =
            cx.new(|cx| InputState::new(window, cx).placeholder("A name or user@address"));
        let command = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("nbvpn connect");
            s.set_value(command, window, cx);
            s
        });
        let on_enter = cx.subscribe_in(&ssh_host, window, |this, _, event: &InputEvent, _, cx| {
            if let InputEvent::PressEnter { .. } = event {
                this.look_at_typed(cx);
            }
        });
        Self {
            ssh_host,
            command,
            _on_enter: on_enter,
        }
    }
}

impl NewTunnel {
    /// The container or machine chosen, by name, for the steps that speak
    /// of it.
    fn chosen_name(&self) -> String {
        match self.machines.vm.answered() {
            Some(host) if self.machines.vm.on => host.0.clone(),
            _ => self.machines.chosen().0.clone(),
        }
    }

    /// Step 2 for another machine. A container: the command that signs its
    /// client in, or nothing and the person signs in there (decided I); a
    /// virtual machine: the person signs in there (E). Either way the
    /// amber notice says what the company's check covers, and Continue
    /// goes on without a tick.
    /// `pages`: Edit's list of the hosts its sign-in pages opened on
    /// (`pages.rs`), under the command.
    pub(super) fn machine_sign_in(&self, pages: Option<Div>, t: &Theme) -> Div {
        let name = self.chosen_name();
        // Windows: no terminal for a client's command yet (not-now.md).
        if self.machines.vm.on || !cfg!(unix) {
            return div()
                .child(
                    div()
                        .text_size(px(22.))
                        .line_height(px(32.))
                        .font_weight(FontWeight::BOLD)
                        .child(said(&format!("You sign in inside {name}")).about(&name)),
                )
                .child(
                    div().mt(px(10.)).line_height(px(21.)).child(
                        "Its VPN client asks there, in its own window or terminal. Crake takes no part in that sign-in.",
                    ),
                )
                .child(check_notice(&name, t));
        }
        div()
            .child(
                div()
                    .text_size(px(22.))
                    .line_height(px(32.))
                    .font_weight(FontWeight::BOLD)
                    .child("How does the client connect?"),
            )
            .child(
                div().mt(px(10.)).line_height(px(21.)).child(
                    said(&format!(
                        "Crake doesn\u{2019}t know the client in {name}. Type the command that connects, and Crake runs it there and shows you what the client says."
                    ))
                    .about(&name),
                ),
            )
            .child(
                div()
                    .mt(px(16.))
                    .mb(px(6.))
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(said(&format!("Command in {name}")).about(&name)),
            )
            .child(field(&self.machine_fields.command, true, t))
            .child(
                div()
                    .mt(px(6.))
                    .text_size(px(13.))
                    .line_height(px(19.))
                    .text_color(t.muted)
                    .child(
                        said(&format!(
                            "Don\u{2019}t put a password in it: Docker keeps the command in its events. Leave it empty, and you sign in inside {name} yourself."
                        ))
                        .about(&name),
                    ),
            )
            .children(pages)
            .child(check_notice(&name, t))
    }

    /// A container's command, among the fields Add and Save send (none for
    /// a virtual machine, which craked refuses one).
    // practices-allow types: the fields, as craked's API carries them
    pub(super) fn command_field(&self, f: &mut HashMap<String, String>, cx: &Context<Self>) {
        if !self.is_link() || self.machines.vm.on {
            return;
        }
        let command = self.machine_fields.command.read(cx).value();
        f.insert("command".into(), command.trim().to_owned());
    }

    /// Why step `step` can't be left, for another machine.
    pub(super) fn link_problem(&self, step: usize, cx: &Context<Self>) -> Option<String> {
        match step {
            1 => self.machines.problem(),
            2 => self.command_problem(cx),
            _ => None,
        }
    }

    /// Why the command can't be kept as typed (`crake_proto::link::command`).
    fn command_problem(&self, cx: &Context<Self>) -> Option<String> {
        if self.machines.vm.on || !cfg!(unix) {
            return None;
        }
        let typed = self.machine_fields.command.read(cx).value();
        crake_proto::link::command::Command::read(&typed)
            .err()
            .map(|refused| refused.said().to_owned())
    }
}

/// The amber notice of step 2 (E): the company's check sees the machine,
/// not this computer.
fn check_notice(name: &str, t: &Theme) -> impl IntoElement + use<> {
    {
        let check = format!(
            "Some companies check a computer before they let it in (FortiClient with EMS, Cisco\u{2019}s posture check). Their check covers {name}, while what you open comes from this computer, which it never saw. Their IT may see that as going round the check, and you are the one held to it. Ask them first. Going on is your decision."
        );
        div()
            .id("machine-check")
            .mt(px(16.))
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
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.ink)
                            .child(
                                said(&format!(
                                    "The company\u{2019}s check sees {name}, not this computer."
                                ))
                                .about(name),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(2.))
                            .text_color(t.muted)
                            .child(said(&check).about(name)),
                    ),
            )
            .test_support()
    }
}

impl NewTunnel {
    /// Step 3's line for another machine: why it has no Everything.
    pub(super) fn machine_cant_take_all(&self, muted: gpui_kit::Rgba) -> Div {
        let name = self.chosen_name();
        say(muted).child(
            said(&format!(
                "It can\u{2019}t take everything: the VPN in {name} reaches its gateway through this computer, and that could go into the tunnel too."
            ))
            .about(&name),
        )
    }

    /// Step 3's summing up for another machine: "ACME will use the VPN in
    /// acme-vpn and learn which hosts need it as it goes."
    pub(super) fn machine_summary(&self, cx: &Context<Self>) -> impl IntoElement {
        let route = self.route();
        // Step 1 isn't left without a name.
        let name = self.display_name(cx);
        let machine = self.chosen_name();
        said(&format!(
            "{name} will use the VPN in {machine} and {route}."
        ))
        .about(&machine)
    }
}

/// A sentence under Machine, quiet.
fn say(muted: gpui_kit::Rgba) -> Div {
    div()
        .mt(px(10.))
        .text_size(px(13.))
        .line_height(px(19.))
        .text_color(muted)
}

/// Under a container's name: whether it runs, and its image; that the
/// switch starts it (G); or that it usually can't hold a VPN.
fn machine_sub(found: &Found) -> Div {
    let state = if found.running {
        "Container, running"
    } else {
        "Container, not running"
    };
    match (found.can_hold, found.running) {
        (false, _) => div().child(format!("{state} \u{b7} usually can\u{2019}t hold a VPN")),
        (true, true) => div()
            .flex()
            .flex_wrap()
            .child(format!("{state} \u{b7}\u{a0}"))
            .child(div().font_family(fonts::MONO).child(found.image.0.clone())),
        (true, false) => div().child(format!("{state}. Switching the tunnel on starts it.")),
    }
}

/// Why Machine lists no containers.
fn trouble_said(trouble: Trouble) -> &'static str {
    match trouble {
        Trouble::Off => {
            "Docker isn\u{2019}t running, so Crake can\u{2019}t see any containers. Start it and they appear here."
        }
        Trouble::Missing => {
            "Crake didn\u{2019}t find Docker here. A container needs it; a virtual machine doesn\u{2019}t."
        }
        Trouble::Denied => {
            "Docker didn\u{2019}t let Crake see its containers: your account isn\u{2019}t allowed to use it."
        }
    }
}
