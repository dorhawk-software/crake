//! A tunnel through another machine, as the panel says it: waiting for
//! the person to sign in inside, or its VPN down after it was up, with
//! what they can do about it on a line of its own
//! (design/proposals/another-machine/prototype.html), and the machine's
//! name ending the profile line when no such line names it
//! (design/proposals/through-a-machine.html, M).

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
}

impl Waits {
    /// Beside the tunnel's name.
    pub fn words(self) -> &'static str {
        match self {
            Self::ForYou => "Waiting for you",
            Self::VpnDown => "Its VPN is down",
        }
    }
}

/// The machine a tunnel goes through, when it goes through one.
pub fn machine(t: &Tunnel) -> Option<Machine> {
    // practices-allow types: craked's word for the protocol, as client.rs keeps it
    if t.protocol != LINK {
        return None;
    }
    crake_proto::link::machine(&t.gateway)
}

/// What a tunnel through another machine waits for, while it's on and not
/// connected: craked keeps `since` once it was up.
pub fn waits(t: &Tunnel) -> Option<Waits> {
    // practices-allow types: craked's word for the state, as client.rs keeps it
    if t.state != "connecting" || machine(t).is_none() {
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
