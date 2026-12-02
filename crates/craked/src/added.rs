//! What you add to a tunnel by hand: a name, a pattern of names
//! (`*.acme.example`, `**.acme.example`, `*ppt*.acme.example`: `pattern`),
//! an address or a network. Kept until you forget it.

use std::collections::BTreeSet;
use std::fmt;
use std::net::IpAddr;
use std::str::FromStr;
use std::time::SystemTime;

use anyhow::{Error, Result, bail};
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
        let s = s.trim();
        if s.contains('*') {
            return like(s);
        }
        // An address or a network first: 10.40.1.20 would pass as a name.
        let target = s.parse::<Target>();
        if target.is_err() && !numbers(s) {
            if dns::short_name(&dns::normalize(s)) {
                bail!("{s} is a short name. Add its whole name, like {s}.acme.internal.");
            }
            if let Some(name) = Name::new(s) {
                return Ok(Self::Name(name));
            }
        }
        Ok(Self::Target(target?))
    }
}

/// A pattern of names (`*ppt*.acme.example`), or why not.
fn like(s: &str) -> Result<What> {
    match Pattern::new(s) {
        Ok(pattern) => Ok(What::Like(pattern)),
        Err(Refused::TooMuch) => {
            bail!("{s} covers too much. Use a company\u{2019}s own domain, like **.acme.example.")
        }
        Err(Refused::NotOne) => bail!("{s} isn\u{2019}t a name. {RULE}"),
    }
}

/// How a star works, said the same wherever it's explained.
pub const RULE: &str = "A * stands for one part of a name, ** for any number of parts, like *ppt*.acme.example or **.acme.example.";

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
        for wide in ["*.com", "**.co.uk", "*.example", "**"] {
            assert_eq!(
                why(wide),
                format!(
                    "{wide} covers too much. Use a company\u{2019}s own domain, like **.acme.example."
                )
            );
        }
        assert_eq!(
            why("**ppt.acme.example"),
            format!("**ppt.acme.example isn\u{2019}t a name. {RULE}")
        );
        assert_eq!(what("*.acme.co.uk").to_string(), "*.acme.co.uk");
        assert_eq!(
            why("git"),
            "git is a short name. Add its whole name, like git.acme.internal."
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
