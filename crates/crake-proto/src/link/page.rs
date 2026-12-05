//! A sign-in page a container's client opens (decided K's "tab",
//! design/proposals/another-machine-sign-in.html): the client runs
//! `xdg-open <address>`, and Crake's stand-in for it (`crake-link`, named
//! `xdg-open` first in the client's PATH) writes the address to the
//! client's terminal in a sequence of Crake's own. Crake's relay reads it
//! there and opens it in the person's browser. Only an https page with a
//! host is carried (what Crake must keep to, in the proposal).

/// The sequence's start: an operating system command numbered for Crake
/// (7301, as its packet queue), then what it carries.
// practices-allow types: the sequence as terminals write it
pub const START: &str = "\u{1b}]7301;page;";
/// The sequence's end (BEL), as terminals end an operating system command.
pub const END: char = '\u{7}';
/// The name Crake's stand-in has in the client's PATH: the program a
/// Linux client opens a page with.
// practices-allow types: a program's name, as Linux clients call it
pub const STAND_IN: &str = "xdg-open";
/// The longest address carried, in bytes (a single sign-on's addresses
/// carry a request in them; 8 KiB is what servers commonly take).
pub const LONGEST: usize = 8192;

/// A TCP port: where a client listens for its page's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Port(pub u16);

/// An https page a client asked to open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page(String);

/// Why an address isn't carried, said to the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not https (http, a file, another scheme).
    NotHttps,
    /// https with no host.
    NoHost,
    /// Over `LONGEST`, or with a character no address has.
    NotAnAddress,
}

impl Refused {
    pub fn said(self) -> &'static str {
        match self {
            Self::NotHttps => "Crake opens only https pages for a sign-in.",
            Self::NoHost => "The page\u{2019}s address names no host.",
            Self::NotAnAddress => "That isn\u{2019}t a page\u{2019}s address.",
        }
    }
}

impl Page {
    /// An address the client gave, if Crake carries it.
    // practices-allow types: the address as the client wrote it
    pub fn read(address: &str) -> Result<Self, Refused> {
        if address.len() > LONGEST || address.chars().any(|c| c.is_control() || c == ' ') {
            return Err(Refused::NotAnAddress);
        }
        let Some(rest) = address
            .get(..HTTPS.len())
            .filter(|scheme| scheme.eq_ignore_ascii_case(HTTPS))
            .map(|_| &address[HTTPS.len()..])
        else {
            return Err(Refused::NotHttps);
        };
        if host_of(rest).is_empty() {
            return Err(Refused::NoHost);
        }
        Ok(Self(address.to_owned()))
    }

    pub fn address(&self) -> &str {
        &self.0
    }

    /// Its host, as the person is shown it before it opens.
    pub fn host(&self) -> &str {
        host_of(&self.0[HTTPS.len()..])
    }

    /// The sequence the stand-in writes to the terminal.
    pub fn sequence(&self) -> String {
        format!("{START}{}{END}", self.0)
    }
}

// practices-allow types: the scheme as addresses write it
const HTTPS: &str = "https://";

/// The host of what follows `https://`: up to the path, query or
/// fragment, without a user's part or the port.
// practices-allow types: an address's own text, read here only
fn host_of(rest: &str) -> &str {
    let authority = rest.find(['/', '?', '#']).map_or(rest, |end| &rest[..end]);
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    if host.starts_with('[') {
        // An IPv6 address keeps its colons.
        return host.find(']').map_or(host, |end| &host[..=end]);
    }
    host.split_once(':').map_or(host, |(name, _)| name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_https_page_is_carried_with_its_host() {
        let page = Page::read("https://login.nordbank.example/sso?state=a1#x").unwrap();
        assert_eq!(page.host(), "login.nordbank.example");
        assert_eq!(
            page.sequence(),
            "\u{1b}]7301;page;https://login.nordbank.example/sso?state=a1#x\u{7}"
        );
        let page = Page::read("HTTPS://jana@sso.nordbank.example:8443/").unwrap();
        assert_eq!(page.host(), "sso.nordbank.example");
        let page = Page::read("https://[2001:db8::1]:8443/sso").unwrap();
        assert_eq!(page.host(), "[2001:db8::1]");
    }

    #[test]
    fn only_https_pages_with_a_host_are_carried() {
        assert_eq!(
            Page::read("http://login.nordbank.example/"),
            Err(Refused::NotHttps)
        );
        assert_eq!(Page::read("file:///etc/passwd"), Err(Refused::NotHttps));
        assert_eq!(Page::read("https://"), Err(Refused::NoHost));
        assert_eq!(Page::read("https:///sso"), Err(Refused::NoHost));
        assert_eq!(
            Page::read("https://a.example/\u{7}\u{1b}]0;x"),
            Err(Refused::NotAnAddress)
        );
        assert_eq!(
            Page::read(&format!("https://a.example/{}", "a".repeat(LONGEST))),
            Err(Refused::NotAnAddress)
        );
    }
}
