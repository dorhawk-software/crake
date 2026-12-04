//! A tunnel through another machine, as the panel says it: waiting for
//! the person to sign in inside, or its VPN down after it was up, with
//! what they can do about it on a line of its own
//! (design/proposals/another-machine/prototype.html), and the machine's
//! name ending the profile line when no such line names it
//! (design/proposals/through-a-machine.html, M). Whether the client's
//! container runs is the app's own knowledge (`docker events`, followed
//! while the tunnel is on): stopped, it says so and offers to start it.

use crake_proto::link::Machine;

use crate::client::Tunnel;

/// craked's word for a tunnel through another machine.
const LINK: &str = "link";

/// Why a tunnel through another machine isn't connected while it's on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waits {
    /// Nobody has signed in inside yet.
    ForYou,
    /// Its VPN was up and went down.
    VpnDown,
    /// The client's container stopped.
    Stopped,
    /// Crake is starting it (the panel's Start it).
    Starting,
}

impl Waits {
    /// Beside the tunnel's name.
    pub fn words(self) -> &'static str {
        match self {
            Self::ForYou => "Waiting for you",
            Self::VpnDown => "Its VPN is down",
            Self::Stopped => "Stopped",
            Self::Starting => "Starting\u{2026}",
        }
    }
}

/// The client's container, as Docker said it last while the tunnel is on;
/// craked doesn't know it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Running {
    /// Nothing said: as craked has the tunnel.
    #[default]
    Unheard,
    Stopped,
    Starting,
}

/// What Docker says of the client's container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Started,
    Stopped,
}

impl From<Event> for Running {
    fn from(event: Event) -> Self {
        match event {
            // Running again: craked's word on the tunnel holds.
            Event::Started => Self::Unheard,
            Event::Stopped => Self::Stopped,
        }
    }
}

/// What the app heard of a tunnel's container, kept while the tunnel is
/// on (switched off, there's nothing to say of it).
pub fn hear(tunnels: &mut [Tunnel], name: &str, running: Running) {
    for t in tunnels
        .iter_mut()
        .filter(|t| t.name == name && on(&t.state))
    {
        t.machine = running;
    }
}

/// craked's tunnels, new, keep what the app heard of their containers;
/// a tunnel switched off forgets it.
pub fn keep(was: &[Tunnel], now: &mut [Tunnel]) {
    for t in now {
        let heard = was.iter().find(|w| w.name == t.name).map(|w| w.machine);
        t.machine = match heard {
            Some(running) if on(&t.state) => running,
            _ => Running::Unheard,
        };
    }
}

/// Switched on: coming up or up.
// practices-allow types: craked's words for the state, as client.rs keeps them
fn on(state: &str) -> bool {
    matches!(state, "connecting" | "connected")
}

/// The machine a tunnel goes through, when it goes through one.
pub fn machine(t: &Tunnel) -> Option<Machine> {
    // practices-allow types: craked's word for the protocol, as client.rs keeps it
    if t.protocol != LINK {
        return None;
    }
    crake_proto::link::machine(&t.gateway)
}

/// What the machine is, as tunnel detail labels it: a container, or a
/// machine ssh reaches.
pub fn place_word(t: &Tunnel) -> Option<&'static str> {
    machine(t)?;
    Some(match crate::link::Place::read(&t.gateway).ok()? {
        crate::link::Place::Container(_) => "Container",
        crate::link::Place::Ssh(_) => "Machine",
    })
}

/// What a tunnel through another machine waits for, while it's on and not
/// connected: craked keeps `since` once it was up.
pub fn waits(t: &Tunnel) -> Option<Waits> {
    if !on(&t.state) || machine(t).is_none() {
        return None;
    }
    match t.machine {
        Running::Stopped => return Some(Waits::Stopped),
        Running::Starting => return Some(Waits::Starting),
        Running::Unheard => {}
    }
    // practices-allow types: craked's word for the state, as client.rs keeps it
    if t.state != "connecting" {
        return None;
    }
    Some(if t.since > 0 {
        Waits::VpnDown
    } else {
        Waits::ForYou
    })
}

/// The line under the tunnel: what the person can do about it, and the
/// machine it names.
pub struct Need {
    pub machine: Machine,
    pub words: String,
}

/// What the person can do about a tunnel that waits in its machine.
pub fn need(t: &Tunnel) -> Option<Need> {
    let machine = machine(t)?;
    let name = &machine.0;
    let words = match waits(t)? {
        Waits::ForYou => format!("Sign in inside {name}."),
        Waits::VpnDown => format!(
            "If {name} asks, sign in there. What goes through it can\u{2019}t be reached until it\u{2019}s back."
        ),
        Waits::Stopped => format!(
            "{name} isn\u{2019}t running. What goes through it can\u{2019}t be reached until it\u{2019}s back."
        ),
        Waits::Starting => format!("Then you sign in inside {name}."),
    };
    Some(Need { machine, words })
}

/// The machine's name, to end the profile line with " · in acme-vpn":
/// only where no line under the row names it already.
pub fn named_in_profile(t: &Tunnel) -> Option<Machine> {
    need(t).is_none().then(|| machine(t)).flatten()
}

/// The machine of the tunnel a log entry names, among `tunnels`.
// practices-allow types: a log entry's tunnel, as craked's log names it
pub fn of_tunnel(tunnels: &[Tunnel], tunnel: Option<&str>) -> Option<Machine> {
    tunnels
        .iter()
        .find(|t| Some(t.name.as_str()) == tunnel)
        .and_then(machine)
}

/// A sentence drawn with the machine's name in mono, as a host's is ("The
/// VPN in acme-vpn is down.").
pub fn said(text: &str, machine: Option<&Machine>) -> crate::said::Said {
    let said = crate::said::said(text);
    match machine {
        Some(machine) => said.about(&machine.0),
        None => said,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // practices-allow types: craked's words and clock, as client.rs keeps them
    fn link(state: &str, since: u64) -> Tunnel {
        Tunnel {
            name: "acme".into(),
            protocol: LINK.into(),
            gateway: "container:acme-vpn".into(),
            state: state.into(),
            since,
            ..Default::default()
        }
    }

    #[test]
    fn it_waits_for_you_then_for_its_vpn() {
        let waiting = link("connecting", 0);
        assert_eq!(waits(&waiting), Some(Waits::ForYou));
        let words = |t: &Tunnel| need(t).map(|n| n.words);
        assert_eq!(words(&waiting).as_deref(), Some("Sign in inside acme-vpn."));
        let down = link("connecting", 1_790_000_000);
        assert_eq!(waits(&down), Some(Waits::VpnDown));
        assert_eq!(
            words(&down).as_deref(),
            Some(
                "If acme-vpn asks, sign in there. What goes through it can\u{2019}t be reached until it\u{2019}s back."
            )
        );
        for (t, name) in [(&waiting, None), (&down, None)] {
            assert_eq!(named_in_profile(t), name);
        }
    }

    #[test]
    fn connected_or_off_the_profile_line_names_the_machine() {
        // practices-allow types: craked's words for the states, as client.rs keeps them
        for state in ["connected", "off", "trouble"] {
            let t = link(state, 0);
            assert_eq!(waits(&t), None);
            assert_eq!(named_in_profile(&t), Some(Machine("acme-vpn".into())));
        }
    }

    #[test]
    fn a_log_entry_s_tunnel_names_its_machine() {
        let tunnels = [
            Tunnel {
                name: "acme".into(),
                ..link("connected", 0)
            },
            Tunnel {
                name: "home".into(),
                ..Default::default()
            },
        ];
        let acme = Some(Machine("acme-vpn".into()));
        assert_eq!(of_tunnel(&tunnels, Some("acme")), acme);
        assert_eq!(of_tunnel(&tunnels, Some("home")), None);
        assert_eq!(of_tunnel(&tunnels, None), None);
    }

    #[test]
    fn a_stopped_container_says_so_until_it_starts() {
        let mut stopped = link("connecting", 1_790_000_000);
        stopped.machine = Running::Stopped;
        assert_eq!(waits(&stopped), Some(Waits::Stopped));
        assert_eq!(
            need(&stopped).map(|n| n.words).as_deref(),
            Some(
                "acme-vpn isn\u{2019}t running. What goes through it can\u{2019}t be reached until it\u{2019}s back."
            )
        );
        let mut starting = link("connected", 1_790_000_000);
        starting.machine = Running::Starting;
        assert_eq!(waits(&starting), Some(Waits::Starting));
        assert_eq!(
            need(&starting).map(|n| n.words).as_deref(),
            Some("Then you sign in inside acme-vpn.")
        );
    }

    #[test]
    fn tunnel_detail_names_a_container_or_a_machine() {
        assert_eq!(place_word(&link("connected", 1)), Some("Container"));
        let over_ssh = Tunnel {
            gateway: "ssh:acme-vm".into(),
            ..link("connected", 1)
        };
        assert_eq!(place_word(&over_ssh), Some("Machine"));
        let other = Tunnel {
            protocol: "anyconnect".into(),
            ..link("connected", 1)
        };
        assert_eq!(place_word(&other), None);
    }

    #[test]
    fn docker_is_heard_only_while_the_tunnel_is_on() {
        let on = link("connecting", 1);
        let mut tunnels = vec![on];
        hear(&mut tunnels, "acme", Event::Stopped.into());
        assert!(tunnels.iter().all(|t| t.machine == Running::Stopped));
        hear(&mut tunnels, "acme", Running::Starting);
        assert!(tunnels.iter().all(|t| t.machine == Running::Starting));
        hear(&mut tunnels, "acme", Event::Started.into());
        assert!(tunnels.iter().all(|t| t.machine == Running::Unheard));
        let switched_off = link("off", 0);
        let mut off = vec![switched_off];
        hear(&mut off, "acme", Event::Stopped.into());
        assert!(off.iter().all(|t| t.machine == Running::Unheard));
    }

    #[test]
    fn what_was_heard_is_kept_while_the_tunnel_is_on() {
        let mut was = link("connecting", 1);
        was.machine = Running::Stopped;
        let other = Tunnel {
            name: "other".into(),
            ..link("connecting", 1)
        };
        let mut now = vec![link("connecting", 1), other];
        keep(std::slice::from_ref(&was), &mut now);
        let heard: Vec<Running> = now.iter().map(|t| t.machine).collect();
        assert_eq!(heard, [Running::Stopped, Running::Unheard]);
        // Switched off (Dismiss): forgotten.
        let switched_off = link("off", 0);
        let mut off = vec![switched_off];
        keep(&[was], &mut off);
        assert!(off.iter().all(|t| t.machine == Running::Unheard));
    }

    #[test]
    fn another_tunnel_goes_through_no_machine() {
        let t = Tunnel {
            protocol: "anyconnect".into(),
            gateway: "container:not-a-machine".into(),
            state: "connecting".into(),
            ..Default::default()
        };
        assert_eq!(machine(&t), None);
        assert_eq!(waits(&t), None);
        assert!(need(&t).is_none());
    }
}
