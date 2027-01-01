//! What was typed in "Check a host": a name or an address, with a port or
//! without, also as it's copied from a browser.

use std::net::{IpAddr, SocketAddr};

use anyhow::{Result, bail};
use crake_proto::check::USUAL_PORT;

use crate::added::Name;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Host {
    Name(Name),
    Address(IpAddr),
}

/// The host to look at, and the port it's tried on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Typed {
    pub host: Host,
    pub port: u16,
}

/// What an `http://` address means without a port.
const PLAIN_WEB_PORT: u16 = 80;

impl Typed {
    /// `whole` gives a short name's whole one, if you chose it.
    pub fn read(text: &str, whole: impl Fn(&str) -> Option<Name>) -> Result<Self> {
        let text = text.trim();
        let Written { host, usual } = Written::of(text);
        if let Some(typed) = address(host, usual) {
            return Ok(typed);
        }
        let (name, port) = match host.rsplit_once(':') {
            Some((name, port)) => (name, port.parse().ok().filter(|p| *p > 0)),
            None => (host, Some(usual)),
        };
        let Some(port) = port else {
            bail!("{text} isn\u{2019}t a name or an address with a port.");
        };
        let short = crate::dns::normalize(name);
        if crate::dns::short_name(&short) {
            let Some(name) = whole(&short) else {
                bail!("{name} is a short name. Type its whole name, like {name}.acme.internal.");
            };
            return Ok(Self {
                host: Host::Name(name),
                port,
            });
        }
        // Digits and dots that are no address (10.40.1) pass as a name.
        let numbers = name.bytes().all(|b| b.is_ascii_digit() || b == b'.');
        match Name::new(name).filter(|_| !numbers) {
            Some(name) => Ok(Self {
                host: Host::Name(name),
                port,
            }),
            None if text.is_empty() => bail!("Type a name or an address."),
            None => bail!("{text} isn\u{2019}t a name or an address."),
        }
    }
}

/// A web address less its page: the host, and the port its kind means.
struct Written<'a> {
    // practices-allow types: what someone typed, not read yet
    host: &'a str,
    // practices-allow types: a TCP port, as the system numbers them
    usual: u16,
}

impl<'a> Written<'a> {
    fn of(text: &'a str) -> Self {
        let (rest, usual) = match text.strip_prefix("http://") {
            Some(rest) => (rest, PLAIN_WEB_PORT),
            None => (text.strip_prefix("https://").unwrap_or(text), USUAL_PORT),
        };
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let host = &rest[..end];
        Self { host, usual }
    }
}

/// An address, on its own port if it has one; IPv6 in brackets or bare.
// practices-allow types: what someone typed, as they typed it
fn address(host: &str, usual: u16) -> Option<Typed> {
    let at = |address, port| Typed {
        host: Host::Address(address),
        port,
    };
    if let Ok(whole) = host.parse::<SocketAddr>() {
        return (whole.port() > 0).then(|| at(whole.ip(), whole.port()));
    }
    let bare = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host);
    bare.parse().ok().map(|ip| at(ip, usual))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Result<Typed> {
        Typed::read(text, |short| {
            // practices-allow types: the one short name this test chose a whole one for
            (short == "wiki").then(|| Name::new("wiki.acme.internal").unwrap())
        })
    }

    fn name(text: &str, port: u16) -> Typed {
        Typed {
            host: Host::Name(Name::new(text).unwrap()),
            port,
        }
    }

    fn at(text: &str, port: u16) -> Typed {
        Typed {
            host: Host::Address(text.parse().unwrap()),
            port,
        }
    }

    #[test]
    fn a_name_or_an_address_as_people_type_it() {
        for (text, read_as) in [
            (" Git.ACME.internal ", name("git.acme.internal", 443)),
            ("git.acme.internal:8443", name("git.acme.internal", 8443)),
            (
                "https://git.acme.internal/crake?tab=1",
                name("git.acme.internal", 443),
            ),
            ("http://git.acme.internal", name("git.acme.internal", 80)),
            ("http://192.0.2.7:8080/", at("192.0.2.7", 8080)),
            ("192.0.2.7", at("192.0.2.7", 443)),
            ("2001:db8::7", at("2001:db8::7", 443)),
            ("[2001:db8::7]", at("2001:db8::7", 443)),
            ("[2001:db8::7]:22", at("2001:db8::7", 22)),
            ("wiki", name("wiki.acme.internal", 443)),
        ] {
            assert_eq!(read(text).unwrap(), read_as, "{text}");
        }
    }

    #[test]
    fn what_is_neither_is_said() {
        let refused = |text| read(text).unwrap_err().to_string();
        assert_eq!(refused(""), "Type a name or an address.");
        for text in ["10.40.1", "git acme", "git..acme.internal", "192.0.2.7:0"] {
            let said = format!("{text} isn\u{2019}t a name or an address");
            assert!(refused(text).starts_with(&said), "{}", refused(text));
        }
        assert_eq!(
            refused("git.acme.internal:0"),
            "git.acme.internal:0 isn\u{2019}t a name or an address with a port."
        );
        assert_eq!(
            refused("expert"),
            "expert is a short name. Type its whole name, like expert.acme.internal."
        );
    }
}
