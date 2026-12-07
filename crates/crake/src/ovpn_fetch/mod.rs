//! A .ovpn profile from an address (design/proposals/ovpn-from-address.html,
//! B, chosen by the user 2026-12-07: "support importing ovpn from url").
//! The app fetches it, as the person, never craked: once, with curl
//! (`-q`, https only, 1 MB at most), and keeps it as an imported file's copy
//! is. The address isn't kept, and only its host is ever written down: it
//! may carry a token.

mod curl;
mod proxy;

use crake_proto::openvpn_profile;

/// The most a profile may be, read by Crake itself (curl is told so too).
const LARGEST: usize = 1024 * 1024;

/// A server, as people read it in an address: no scheme, user or path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Host(pub String);

impl std::fmt::Display for Host {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// An https address a profile is fetched from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    whole: String,
    pub host: Host,
}

impl Address {
    /// The address typed, or what to say instead.
    pub fn parse(typed: &str) -> Result<Self, String> {
        let whole = typed.trim();
        let Some(rest) = strip_prefix_ignoring_case(whole, "https://") else {
            return Err(if whole.contains("://") {
                "Crake takes profiles from https addresses only, which nobody on the way can change.".into()
            } else {
                "Paste the whole address, starting with https://.".into()
            });
        };
        let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
        // Someone's name and password before an @ is never shown.
        let server = authority.rsplit('@').next().unwrap_or_default();
        let host = without_port(server);
        if host.is_empty() {
            return Err("That address names no server.".into());
        }
        Ok(Self {
            whole: whole.to_owned(),
            host: Host(host.to_owned()),
        })
    }

    /// The address as typed (for the browser, never a log).
    pub fn as_typed(&self) -> &str {
        &self.whole
    }

    /// The name a profile gets from the file the address ends in, as a
    /// file's does: "client" from …/client.ovpn.
    pub fn file_name(&self) -> String {
        let path = self.whole.split(['?', '#']).next().unwrap_or_default();
        let last = path.rsplit('/').next().unwrap_or_default();
        crate::ovpn_file::profile_name(std::path::Path::new(last))
    }
}

/// "https://" and the rest, whatever case the scheme was typed in.
fn strip_prefix_ignoring_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

/// A server's name or address without its port: `[2001:db8::1]:8443`
/// keeps its brackets.
fn without_port(server: &str) -> &str {
    if server.starts_with('[') {
        return server
            .split_once(']')
            .map_or(server, |(v6, _)| &server[..=v6.len()]);
    }
    server.split(':').next().unwrap_or_default()
}

/// A profile fetched and read.
#[derive(Clone, Debug)]
pub struct Got {
    /// What craked keeps.
    pub text: String,
    /// The gateway it names.
    pub remote: String,
    /// The server it came from, after any redirect.
    pub from: Host,
}

/// Why no profile was taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotTaken {
    /// A web page came back (a sign-in page, most likely).
    WebPage(Host),
    /// The server turned the request down (401, 403): it wants a sign-in.
    TurnedDown(Host),
    /// This computer doesn't trust the server's certificate.
    Untrusted(Host),
    /// The profile names a file instead of carrying it (as written there).
    NeedsFile(String),
    /// Anything else, said for people.
    Said(String),
}

impl NotTaken {
    /// Under the field, in the copy voice.
    pub fn said(&self) -> String {
        match self {
            Self::WebPage(host) => format!(
                "{host} sent a web page, not a profile. It may want you to sign in first: get the profile in your browser, then import the file."
            ),
            Self::TurnedDown(host) => format!(
                "{host} wants you to sign in first: get the profile in your browser, then import the file."
            ),
            Self::Untrusted(host) => format!(
                "This computer doesn\u{2019}t trust {host}\u{2019}s certificate, so Crake took no profile from it. Get the profile in your browser, then import the file."
            ),
            Self::NeedsFile(file) => format!(
                "The profile needs {file}, a file Crake can\u{2019}t get from an address. Get both in your browser, then import the file."
            ),
            Self::Said(said) => said.clone(),
        }
    }

    /// Whether the browser is the way on: Open it in your browser.
    pub fn browser_helps(&self) -> bool {
        matches!(self, Self::WebPage(_) | Self::TurnedDown(_))
    }
}

/// Fetch and read the profile at `address` (blocking: call it off the
/// window's thread).
pub fn fetch(address: &Address) -> Result<Got, NotTaken> {
    if cfg!(test) {
        return fake::asked(&address.whole);
    }
    let answer = curl::get(address)?;
    read(&address.host, answer)
}

/// Tests' answers, by address: no test reaches the network, and one that
/// asks an address it gave no answer for fails, saying which.
pub mod fake {
    use std::sync::Mutex;

    use super::{Got, NotTaken};

    /// One address's answer.
    struct Answer {
        // practices-allow types: the address as a test types it
        address: String,
        answer: Result<Got, NotTaken>,
    }

    static ANSWERS: Mutex<Vec<Answer>> = Mutex::new(Vec::new());

    /// What fetching `address` gives, from now on.
    #[cfg(test)]
    pub fn answer(address: &str, answer: Result<Got, NotTaken>) {
        let mut answers = ANSWERS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        answers.retain(|a| a.address != address);
        answers.push(Answer {
            address: address.to_owned(),
            answer,
        });
    }

    pub(super) fn asked(address: &str) -> Result<Got, NotTaken> {
        let answers = ANSWERS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        answers
            .iter()
            .find(|a| a.address == address)
            .map(|a| a.answer.clone())
            .unwrap_or_else(|| {
                panic!("a test fetched {address} with no answer given (ovpn_fetch::fake::answer)")
            })
    }
}

/// What curl brought back from `asked`, read as a profile.
fn read(asked: &Host, answer: curl::Answer) -> Result<Got, NotTaken> {
    let from = answer.host.unwrap_or_else(|| asked.clone());
    if answer.html || looks_like_html(&answer.body) {
        return Err(NotTaken::WebPage(from));
    }
    let text = String::from_utf8_lossy(&answer.body).into_owned();
    if let Some(file) = crate::ovpn_file::named_file(&text) {
        return Err(NotTaken::NeedsFile(file));
    }
    let file = format!("the profile from {from}");
    let profile = openvpn_profile::check(&text).map_err(|r| NotTaken::Said(r.said(&file)))?;
    eprintln!("crake: a profile was taken from {from}");
    Ok(Got {
        text,
        remote: profile.remote,
        from,
    })
}

/// HTML by how it starts, whatever the server called it.
// practices-allow types: an HTTP body, as bytes
fn looks_like_html(body: &[u8]) -> bool {
    let start = String::from_utf8_lossy(&body[..body.len().min(HTML_START)])
        .trim_start()
        .to_ascii_lowercase();
    // practices-allow types: HTML's own openings, as a page starts
    start.starts_with("<!doctype html") || start.starts_with("<html")
}

/// How much of a body tells a page by its start.
const HTML_START: usize = 64;

#[cfg(test)]
mod tests;
