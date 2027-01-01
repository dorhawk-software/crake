//! What one look at a name or an address found (D-Bus `CheckHost`, as
//! JSON): the Traffic window's "Check a host". craked asks the DNS servers
//! an app's question would reach, and tries to reach the host; nothing is
//! learned, routed or logged.

use std::net::IpAddr;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// What's tried when no port was typed: a web page's.
pub const USUAL_PORT: u16 = 443;

/// A tunnel, as it's shown ("ACME").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tunnel(pub String);

impl std::fmt::Display for Tunnel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A domain of a tunnel's ("acme.internal").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Domain(pub String);

impl std::fmt::Display for Domain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The name or address looked at, without its port.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Host(pub String);

impl std::fmt::Display for Host {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Past the network alone, or through a tunnel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Way {
    Direct,
    Through(Tunnel),
}

/// One look, whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub host: Host,
    pub port: u16,
    /// Crake has stepped aside for names outside the tunnels: this
    /// network's DNS doesn't answer through it (macOS, Windows).
    pub aside: bool,
    /// Why those servers were asked; none for an address.
    pub because: Because,
    /// Who was asked for its address, in order.
    pub asked: Vec<Question>,
    /// How it was tried, in order.
    pub tried: Vec<Try>,
    pub found: Found,
}

/// Why the servers asked are the ones an app's question reaches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Because {
    /// An address was typed: nobody was asked.
    Address,
    /// It's one of a tunnel's names.
    Domain(Domain, Tunnel),
    /// You added it to this tunnel.
    Added(Tunnel),
    /// Everything goes through this tunnel.
    Everything(Tunnel),
    /// Your list keeps it out of every tunnel.
    Never,
    /// You left it out of this tunnel.
    LeftOut(Tunnel),
    /// Nobody's in particular: the network is asked first.
    Anyone,
}

/// One DNS question and what came of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    /// Whose servers: the network's (`Direct`) or a tunnel's.
    pub whose: Way,
    pub servers: Vec<IpAddr>,
    pub said: Said,
    pub took: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Said {
    Addresses(Vec<IpAddr>),
    NoSuchName,
    /// The name exists, without an address.
    NoAddress,
    /// The server won't or can't say.
    Refused,
    Silent,
}

/// One connection tried.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Try {
    pub way: Way,
    pub address: IpAddr,
    pub reached: Reached,
    pub took: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reached {
    Answers,
    Refused,
    Unreachable,
    Silent,
}

/// Whether the host goes that way already.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum When {
    Now,
    /// Once an app opens it.
    Opened,
    /// Once you say so ("Ask me first").
    Asked,
}

/// What it comes to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Found {
    /// It answers this way.
    Goes(Way, When),
    /// Its address is known, but the host doesn't answer this way.
    Quiet(Way),
    /// These DNS servers gave no answer.
    DnsSilent(Way),
    /// These DNS servers refused to say.
    DnsRefused(Way),
    /// The name has no address.
    NoAddress,
    /// Nobody asked knows the name.
    NoSuchName,
    /// A tunnel that may know the name wasn't asked.
    Unasked(Unasked),
}

/// Why a tunnel that may know the name wasn't asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unasked {
    /// "Find unknown names through your tunnels" is off.
    Setting,
    /// Crake has stepped aside.
    Aside,
    /// It's one of the names of a tunnel that's off.
    Off(Domain, Tunnel),
    /// It's one of the names of a tunnel that is connecting.
    Connecting(Domain, Tunnel),
}
