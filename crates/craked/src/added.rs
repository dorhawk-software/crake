//! What you add to a tunnel by hand: a name, a pattern of names
//! (`*.acme.example`, `**.acme.example`, `*ppt*.acme.example`: `pattern`),
//! an address or a network. Kept until you forget it.

use std::collections::BTreeSet;
use std::fmt;
use std::net::IpAddr;
use std::str::FromStr;
use std::time::SystemTime;

use anyhow::{Error, Result, anyhow, bail};
use serde::{Deserialize, Serialize};

use crate::dns;
use crate::hosts::Target;
use crate::pattern::{Pattern, Refused};

/// A DNS name of two labels or more: lower case, no trailing dot.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Name(String);

impl Name {
    /// None for anything that isn't one.
    pub fn new(text: &str) -> Option<Self> {
        let name = dns::normalize(text);
        (dns::valid_domain(&name) && name.contains('.')).then_some(Self(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum What {
    /// `dev.nordbank.example`
    Name(Name),
    /// `*ppt*.nordbank.example`, `**.nordbank.example`: the names it fits
    /// (`pattern`).
    Like(Pattern),
    /// An address or a network.
    Target(Target),
}

/// How closely something added fits a name: the name itself, or a pattern
/// it fits, the more letters fixed the closer (`**.dev.nordbank.example`
/// over `**.nordbank.example`, `*ppt*.nordbank.example` over
/// `*.nordbank.example`, one part over any number).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fit {
    Letters(usize),
    Same,
}

impl What {
    /// How it fits `name`, if it does.
    pub fn fit(&self, name: &Name) -> Option<Fit> {
        match self {
            Self::Name(n) => (n == name).then_some(Fit::Same),
            Self::Like(pattern) => pattern
                .fits(name)
                .then_some(Fit::Letters(pattern.letters())),
            Self::Target(_) => None,
        }
    }
}

impl FromStr for What {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        Self::typed(s, None)
    }
}

impl What {
    /// What was typed in "Add a host", for a tunnel whose names end in
    /// `domain`: a refusal's example uses it (design/proposals/patterns.html,
    /// section 3, as the user picked it on 2026-12-02).
    pub fn typed(s: &str, domain: Option<&Name>) -> Result<Self> {
        let s = s.trim();
        if s.contains('*') {
            return like(s, domain);
        }
        // Digits and dots are an address (10.40.1.20 would pass as a name);
        // an address with `:` or a network's `/` is no name either.
        if !numbers(s) {
            if dns::short_name(&dns::normalize(s)) {
                let domain = domain.map_or("acme.internal", |d| d.as_str());
                bail!("{s} is a short name. Add its whole name, like {s}.{domain}.");
            }
            if let Some(name) = Name::new(s) {
                return Ok(Self::Name(name));
            }
        }
        Ok(Self::Target(s.parse()?))
    }
}

/// A pattern of names (`*ppt*.acme.example`), or what is missing, with
/// the tunnel's domain when it's known.
fn like(s: &str, domain: Option<&Name>) -> Result<What> {
    match Pattern::new(s) {
        Ok(pattern) => Ok(What::Like(pattern)),
        Err(Refused::TooMuch) => Err(too_much(s, domain)),
        Err(Refused::NotOne) => Err(not_one(s, domain)),
    }
}

/// No company's domain after the last star: none at all, or one shared
/// by many (`*.com`).
fn too_much(s: &str, domain: Option<&Name>) -> Error {
    let d = domain.map(Name::as_str);
    let bare = !s.rsplit('*').take(1).any(|after| after.contains('.'));
    match (bare, d) {
        (true, Some(d)) => {
            anyhow!("{s} needs a company\u{2019}s own domain after it, like {s}.{d}.")
        }
        (true, None) => anyhow!("{s} needs a company\u{2019}s own domain after it."),
        (false, d) => {
            let d = d.unwrap_or("acme.example");
            anyhow!("{s} covers too much. Use a company\u{2019}s own domain, like **.{d}.")
        }
    }
}

/// Not a pattern: `**` beside letters, or anything else.
fn not_one(s: &str, domain: Option<&Name>) -> Error {
    if !s.split('.').any(two_beside_letters) {
        return anyhow!("{s} isn\u{2019}t a name. {RULE}");
    }
    let one = s.replace("**", "*");
    let like = domain.map(|d| format!(", like **.{d}")).unwrap_or_default();
    anyhow!(
        "{s} isn\u{2019}t a name. Two stars (**) are a whole part{like}; for letters within a \
         part, one star: {one}."
    )
}

/// A part with `**` and letters beside it (`**ppt`).
// practices-allow types: one part of what was typed, and the one spelling of a part that stands for any number
fn two_beside_letters(part: &str) -> bool {
    // practices-allow types: the one spelling of a part that stands for any number
    part.contains("**") && part != "**"
}

/// How a star works, said the same wherever it's explained (tunnel
/// detail's line under "Add a host" says it too, crake's `stars.rs`).
pub const RULE: &str =
    "A star (*) stays within one part of a name; two stars (**) stand for any number of parts.";

/// Digits and dots only: an address with a mistake in it, not a name.
fn numbers(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit() || b == b'.')
}

impl TryFrom<String> for What {
    type Error = Error;
    fn try_from(s: String) -> Result<Self> {
        s.parse()
    }
}

impl From<What> for String {
    fn from(what: What) -> String {
        what.to_string()
    }
}

impl fmt::Display for What {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(name) => write!(f, "{name}"),
            Self::Like(pattern) => write!(f, "{pattern}"),
            Self::Target(target) => write!(f, "{target}"),
        }
    }
}

/// One thing added, and what is sent through the tunnel for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Added {
    pub what: What,
    pub at: SystemTime,
    /// The addresses its names have had, as long as they're used.
    pub addrs: BTreeSet<IpAddr>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn what(s: &str) -> What {
        s.parse().unwrap()
    }

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    #[test]
    fn a_name_a_pattern_an_address_or_a_network() {
        assert_eq!(
            what(" Dev.Nordbank.example. "),
            What::Name(name("dev.nordbank.example"))
        );
        assert_eq!(
            what("*.API.nordbank.example"),
            What::Like(Pattern::new("*.api.nordbank.example").unwrap())
        );
        assert_eq!(
            what("10.40.1.20"),
            What::Target("10.40.1.20".parse().unwrap())
        );
        for same in [
            "10.40.0.0/16",
            "fd40::1",
            "*.api.nordbank.example",
            "**.api.nordbank.example",
        ] {
            assert_eq!(what(same).to_string(), same);
        }
        assert_eq!(
            what("*PPT*.nordbank.example"),
            What::Like(Pattern::new("*ppt*.nordbank.example").unwrap())
        );
        for wrong in ["", "*", "dev.*.example", "10.40.1", "10.40.1.0/99"] {
            assert!(wrong.parse::<What>().is_err(), "{wrong}");
        }
    }

    #[test]
    fn what_covers_too_much_or_is_too_short_is_refused_and_why_is_said() {
        let why = |text: &str| text.parse::<What>().unwrap_err().to_string();
        for wide in ["*.com", "**.co.uk", "*.example"] {
            assert_eq!(
                why(wide),
                format!(
                    "{wide} covers too much. Use a company\u{2019}s own domain, like **.acme.example."
                )
            );
        }
        assert_eq!(
            why("**ppt.acme.example"),
            "**ppt.acme.example isn\u{2019}t a name. Two stars (**) are a whole part; for \
             letters within a part, one star: *ppt.acme.example."
        );
        assert_eq!(
            why("*p pt.acme.example"),
            format!("*p pt.acme.example isn\u{2019}t a name. {RULE}")
        );
        assert_eq!(
            why("**"),
            "** needs a company\u{2019}s own domain after it."
        );
        assert_eq!(what("*.acme.co.uk").to_string(), "*.acme.co.uk");
        assert_eq!(
            why("git"),
            "git is a short name. Add its whole name, like git.acme.internal."
        );
    }

    /// Typed in "Add a host": a refusal says what is missing, with the
    /// tunnel's own domain (design/proposals/patterns.html, section 3).
    #[test]
    fn a_refusal_says_what_is_missing_with_the_tunnels_domain() {
        let acme = Name::new("acme.internal").unwrap();
        let why = |text: &str| What::typed(text, Some(&acme)).unwrap_err().to_string();
        assert_eq!(
            why("*ppt*"),
            "*ppt* needs a company\u{2019}s own domain after it, like *ppt*.acme.internal."
        );
        assert_eq!(
            why("**ppt.acme.internal"),
            "**ppt.acme.internal isn\u{2019}t a name. Two stars (**) are a whole part, like \
             **.acme.internal; for letters within a part, one star: *ppt.acme.internal."
        );
        assert_eq!(
            why("*.com"),
            "*.com covers too much. Use a company\u{2019}s own domain, like **.acme.internal."
        );
        assert_eq!(
            why("git"),
            "git is a short name. Add its whole name, like git.acme.internal."
        );
        assert_eq!(
            RULE,
            "A star (*) stays within one part of a name; two stars (**) stand for any number of parts."
        );
    }

    #[test]
    fn the_closest_fit_is_the_name_itself_then_the_longest_domain() {
        let dev = name("dev.api.nordbank.example");
        let same = what("dev.api.nordbank.example").fit(&dev).unwrap();
        let near = what("*.api.nordbank.example").fit(&dev).unwrap();
        let far = what("**.nordbank.example").fit(&dev).unwrap();
        assert!(same > near && near > far);
        let api = what("*.api.nordbank.example");
        assert_eq!(api.fit(&name("api.nordbank.example")), None);
        assert_eq!(api.fit(&name("myapi.nordbank.example")), None);
        // A pattern fixes more letters than one part of the domain it's in.
        let ppt = name("ppt-portal.nordbank.example");
        let like = what("*ppt*.nordbank.example").fit(&ppt).unwrap();
        let wide = what("*.nordbank.example").fit(&ppt).unwrap();
        let named = what("ppt-portal.nordbank.example").fit(&ppt).unwrap();
        assert!(named > like && like > wide);
        assert_eq!(what("10.40.0.0/16").fit(&dev), None);
    }
}
