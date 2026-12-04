//! New tunnel, step 1, "Another machine" (design/proposals/
//! another-machine.html, decided A and C): last in the protocol list
//! under "Connected by another program"; chosen, the gateway's field
//! leaves and Machine takes its place, the containers the person's Docker
//! knows. Crake puts its own container beside the one chosen when the
//! tunnel is added (C). A virtual machine isn't offered here yet: its row
//! was drawn for a port and a code, and Crake reaches one over ssh now
//! (docs/engineering/not-now.md).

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
    all: bool,
    looking: Option<Task<()>>,
}

impl Machines {
    /// A tunnel's machine as its gateway names it (`container:<name>`).
    // practices-allow types: the tunnel's gateway as craked's API carries it
    pub(super) fn of(gateway: &str) -> Self {
        let chosen = match crate::link::Place::read(gateway) {
            Ok(crate::link::Place::Container(c)) => Some(c.name),
            _ => None,
        };
        Self {
            chosen,
            ..Self::default()
        }
    }

    /// The gateway craked keeps for the chosen container.
    pub(super) fn gateway(&self) -> String {
        format!("container:{}", self.chosen().0)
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
        for (i, found) in shown.iter().enumerate() {
            let place = (shown.len() > 1).then(|| Place::of(i, shown.len()));
            rows = rows.child(self.machine_row(found, place, t, cx));
        }
        let part = div().mt(px(18.)).child(label("Machine")).child(rows);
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
            .when(hidden, |d| d.child(self.show_all_line(t.muted, cx)))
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
        place: Option<Place>,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let on = self.machines.chosen.as_ref() == Some(&found.name);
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
            .bg(if on { t.accent_soft } else { t.surface })
            .cursor_pointer()
            .child(widgets::radio(on, t))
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
        let row = match place {
            Some(place) => place.round(row),
            None => row.rounded(px(8.)),
        };
        let name = found.name.clone();
        row.on_click(cx.listener(move |this, _, _, cx| {
            this.machines.chosen = Some(name.clone());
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

impl NewTunnel {
    /// The container chosen, by name, for the steps that speak of it.
    fn chosen_name(&self) -> String {
        self.machines.chosen().0.clone()
    }

    /// Step 2 for another machine (decided E): the person signs in there,
    /// and the amber notice says what the company's check covers. Continue
    /// goes on without a tick.
    pub(super) fn machine_sign_in(&self, t: &Theme) -> impl IntoElement + use<> {
        let name = self.chosen_name();
        let check = format!(
            "Some companies check a computer before they let it in (FortiClient with EMS, Cisco\u{2019}s posture check). Their check covers {name}, while what you open comes from this computer, which it never saw. Their IT may see that as going round the check, and you are the one held to it. Ask them first. Going on is your decision."
        );
        div()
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
            .child(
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
                                        .about(&name),
                                    ),
                            )
                            .child(
                                div()
                                    .mt(px(2.))
                                    .text_color(t.muted)
                                    .child(said(&check).about(&name)),
                            ),
                    )
                    .test_support(),
            )
    }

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

/// Why Machine lists no containers. A virtual machine isn't offered yet,
/// so "a virtual machine doesn't" is left out of the missing Docker's.
fn trouble_said(trouble: Trouble) -> &'static str {
    match trouble {
        Trouble::Off => {
            "Docker isn\u{2019}t running, so Crake can\u{2019}t see any containers. Start it and they appear here."
        }
        Trouble::Missing => "Crake didn\u{2019}t find Docker here. A container needs it.",
        Trouble::Denied => {
            "Docker didn\u{2019}t let Crake see its containers: your account isn\u{2019}t allowed to use it."
        }
    }
}
