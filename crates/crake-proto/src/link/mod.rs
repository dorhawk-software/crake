//! What craked and `crake-link` say to each other: the helper that runs in
//! the machine a company's VPN runs in (a container, a virtual machine) and
//! opens connections there for this computer ("A VPN client in a container",
//! docs/engineering/not-now.md).
//!
//! The two share one byte stream (`docker run -i`, `ssh -T`), multiplexed
//! into streams by both ends. The helper's first stream starts with its
//! [`Hello`], then says the VPN's state ([`Vpn`]) at once and whenever it
//! changes, as long as the link lasts. Every other stream is one flow: craked's [`Open`], the
//! helper's [`Opened`], then the connection's bytes (TCP) or its datagrams,
//! each in a frame (UDP). How a frame is written: [`frame`].

pub mod command;
pub mod frame;
pub mod page;

use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::line::Direct;

/// This protocol's version. Both ends refuse another one, in a sentence.
/// 2 (2026-12-04): the VPN's state after the Hello, and what it is with
/// it (until then the Hello said what it was, even before it was up).
pub const VERSION: u16 = 2;

/// The helper's first words: what it is, and how it keeps to the VPN.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub version: u16,
    pub helper: Helper,
    pub via: Via,
}

/// The VPN's state, as the helper sees it: up (its device has an
/// address), with what it is, or down (not signed in yet, or gone).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Vpn {
    Down,
    Up(Inside),
}

/// The VPN as the helper sees it from inside, once it's up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inside {
    /// The VPN's addresses inside.
    pub addresses: Vec<IpAddr>,
    /// Its DNS servers.
    pub dns: Vec<IpAddr>,
    /// The domains its DNS answers for, when it says (an empty list: all).
    pub domains: Vec<Domain>,
    /// The VPN's gateways: they stay direct on this computer, or the
    /// client's own packets would come back into the link.
    pub gateways: Vec<IpAddr>,
}

/// The helper as it names itself, with its version ("crake-link 0.21.0"),
/// for the log and for a sentence about versions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Helper(pub String);

/// A DNS domain ("acme.internal").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Domain(pub String);

/// Words for a person, as the other end wrote them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Sentence(pub String);

/// How the helper keeps to the VPN.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Via {
    /// Its link (openconnect's tun device in a container).
    Device { name: Device },
    /// Its address, where the client makes no device of its own (a
    /// FortiClient in a virtual machine puts its address on the ethernet).
    Source { address: IpAddr },
    /// The address the machine's way to the internet leaves from, while
    /// a VPN holds that way (`--source auto`): looked at again every
    /// second, as a client signs in later or comes back with another
    /// address.
    Auto,
}

/// The machine a link tunnel's gateway names, as people know it: the
/// container (`container:acme-vpn/tun0` is acme-vpn) or the ssh host
/// (`ssh:acme-vm` is acme-vm). None for any other gateway.
// practices-allow types: a tunnel's gateway, as its configuration keeps it
pub fn machine(gateway: &str) -> Option<Machine> {
    let place = gateway
        .strip_prefix("container:")
        .or_else(|| gateway.strip_prefix("ssh:"))?;
    let name = place.split_once('/').map_or(place, |(name, _)| name);
    (!name.is_empty()).then(|| Machine(name.to_owned()))
}

/// Which kind of machine a link tunnel's gateway names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `container:<name>[/<device>]`, through Docker.
    Container,
    /// `ssh:<host>[/<device>]`, a machine ssh reaches.
    Ssh,
}

/// The kind of machine `gateway` names; None for any other gateway.
// practices-allow types: a tunnel's gateway, as its configuration keeps it
pub fn kind(gateway: &str) -> Option<Kind> {
    machine(gateway)?;
    // practices-allow types: the gateway's own prefix, the format this reads
    if gateway.starts_with("container:") {
        Some(Kind::Container)
    } else {
        Some(Kind::Ssh)
    }
}

/// A machine's name, as [`machine`] reads it from a gateway.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine(pub String);

/// A network device's name inside ("tun0").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Device(pub String);

/// What craked asks for on a new stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Open {
    Tcp { to: SocketAddr },
    Udp { to: SocketAddr },
}

/// How opening it went, inside.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Opened {
    /// The bytes follow.
    Connected,
    /// It didn't connect, the way a direct attempt doesn't.
    Not { how: Direct },
    /// The helper couldn't try.
    Failed { why: Sentence },
}

impl Opened {
    /// No answer, after waiting so long.
    pub fn no_answer(waited: Duration) -> Self {
        Self::Not {
            how: Direct::NoAnswer { waited },
        }
    }
}

impl Hello {
    /// The helper's Hello as this side understands it, or why not.
    pub fn agrees(&self) -> Result<(), LinkError> {
        if self.version == VERSION {
            return Ok(());
        }
        Err(LinkError::Version {
            theirs: self.version,
            helper: self.helper.clone(),
        })
    }
}

/// Why the other end's words couldn't be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkError {
    /// A frame said it is longer than its kind may be.
    TooLong { bytes: usize, most_bytes: usize },
    /// A message that isn't what was expected.
    NotUnderstood { why: Sentence },
    /// The helper speaks another version.
    Version { theirs: u16, helper: Helper },
}

impl std::fmt::Display for LinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLong { bytes, most_bytes } => write!(
                f,
                "The other end sent {bytes} bytes in one piece, more than the {most_bytes} it may."
            ),
            Self::NotUnderstood { why } => {
                write!(
                    f,
                    "The other end said something Crake can't read: {}.",
                    why.0
                )
            }
            Self::Version { theirs, helper } => write!(
                f,
                "{} speaks version {theirs} of the link, and this Crake {VERSION}. \
                 Update the older one.",
                helper.0
            ),
        }
    }
}

impl std::error::Error for LinkError {}

#[cfg(test)]
mod tests {
    use super::frame::{Frame, message, read_message};
    use super::*;

    fn hello() -> Hello {
        Hello {
            version: VERSION,
            helper: Helper("crake-link 0.21.0".into()),
            via: Via::Device {
                name: Device("tun0".into()),
            },
        }
    }

    fn up() -> Vpn {
        Vpn::Up(Inside {
            addresses: vec!["10.40.255.50".parse().unwrap()],
            dns: vec!["10.40.0.2".parse().unwrap()],
            domains: vec![Domain("acme.internal".into())],
            gateways: vec!["192.0.2.10".parse().unwrap()],
        })
    }

    fn there_and_back<T: Serialize + serde::de::DeserializeOwned>(said: &T) -> T {
        let sent = message(said);
        let read = read_message::<T>(sent.bytes()).unwrap().unwrap();
        assert_eq!(read.used_bytes, sent.bytes().len());
        read.said
    }

    #[test]
    fn a_hello_goes_there_and_back() {
        let read = there_and_back(&hello());
        assert_eq!(read, hello());
        assert_eq!(read.agrees(), Ok(()));
    }

    #[test]
    fn the_vpn_s_state_goes_there_and_back() {
        assert_eq!(there_and_back(&up()), up());
        let down = serde_json::to_string(&Vpn::Down).unwrap();
        assert_eq!(down, r#""down""#);
        assert_eq!(there_and_back(&Vpn::Down), Vpn::Down);
    }

    #[test]
    fn a_link_s_gateway_names_its_machine() {
        let name = |g| machine(g).map(|m| m.0);
        assert_eq!(name("container:acme-vpn"), Some("acme-vpn".into()));
        assert_eq!(name("container:acme-vpn/tun1"), Some("acme-vpn".into()));
        assert_eq!(name("ssh:root@acme-vm/eth0"), Some("root@acme-vm".into()));
        assert_eq!(name("vpn.acme.example"), None);
        assert_eq!(name("container:"), None);
        assert_eq!(kind("container:acme-vpn/tun0"), Some(Kind::Container));
        assert_eq!(kind("ssh:acme-vm"), Some(Kind::Ssh));
        assert_eq!(kind("ssh:"), None);
        assert_eq!(kind("vpn.acme.example"), None);
    }

    #[test]
    fn a_source_address_is_a_way_too() {
        let mut vm = hello();
        vm.via = Via::Source {
            address: "172.20.104.252".parse().unwrap(),
        };
        let json = serde_json::to_string(&vm).unwrap();
        assert!(
            json.contains(r#""via":{"source":{"address":"172.20.104.252"}}"#),
            "{json}"
        );
        assert_eq!(there_and_back(&vm), vm);
        vm.via = Via::Auto;
        let json = serde_json::to_string(&vm).unwrap();
        assert!(json.contains(r#""via":"auto""#), "{json}");
        assert_eq!(there_and_back(&vm), vm);
    }

    #[test]
    fn another_version_is_refused_in_a_sentence() {
        let mut newer = hello();
        newer.version = VERSION + 1;
        let refused = newer.agrees().unwrap_err();
        assert_eq!(
            refused.to_string(),
            format!(
                "crake-link 0.21.0 speaks version {} of the link, and this Crake {VERSION}. \
                 Update the older one.",
                VERSION + 1
            )
        );
    }

    #[test]
    fn each_way_of_opening_and_its_answer_goes_there_and_back() {
        let to: SocketAddr = "10.40.1.14:443".parse().unwrap();
        for open in [Open::Tcp { to }, Open::Udp { to }] {
            assert_eq!(there_and_back(&open), open);
        }
        for opened in [
            Opened::Connected,
            Opened::Not {
                how: Direct::Refused,
            },
            Opened::Not {
                how: Direct::Unreachable,
            },
            Opened::no_answer(Duration::from_millis(3000)),
            Opened::Failed {
                why: Sentence("tun0 is gone".into()),
            },
        ] {
            assert_eq!(there_and_back(&opened), opened);
        }
    }

    #[test]
    fn words_that_arent_a_message_are_said_so() {
        let sent = Frame::of(b"{\"ping\":1}").unwrap();
        let refused = read_message::<Open>(sent.bytes()).unwrap_err();
        let LinkError::NotUnderstood { why } = &refused else {
            panic!("{refused:?}");
        };
        assert!(why.0.contains("unknown variant `ping`"), "{}", why.0);
        assert_eq!(
            refused.to_string(),
            format!("The other end said something Crake can't read: {}.", why.0)
        );
    }
}
