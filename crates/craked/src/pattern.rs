//! A pattern of names added by hand (`*ppt*.acme.example`): a `*` stands
//! for letters of its own part of a name, never for a dot, so patterns
//! aren't nested: `*ppt*.acme.example` takes ppt-portal.acme.example and
//! myppt2.acme.example, not api.ppt-portal.acme.example. In front, `*.`
//! keeps its meaning, every name under what follows (`*.*ppt*.acme.example`
//! takes api.ppt-portal.acme.example, and names under it). The parts after
//! the last `*` are a company's own domain: `*.example` and `dev.*.com`
//! cover too much (decided by the user, 2026-12-01, for 0.20.0).

use std::fmt;

use crate::added::Name;
use crate::dns;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pattern {
    /// As written: lower case, no trailing dot.
    text: String,
    /// The domain after its last `*`: acme.example.
    domain: Name,
}

/// Why a pattern isn't taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// Not a pattern of names at all.
    NotOne,
    /// Its fixed parts are no company's own domain.
    TooMuch,
}

impl Pattern {
    /// A text with a `*` that isn't `*.name` alone (that's every name under
    /// one, `What::Under`).
    pub fn new(text: &str) -> Result<Self, Refused> {
        let text = dns::normalize(text);
        let Some(star) = text.rfind('*') else {
            return Err(Refused::NotOne);
        };
        let under = text
            .strip_prefix("*.")
            .is_some_and(|rest| !rest.contains('*'));
        if under || !dns::valid_domain(&text.replace('*', "x")) {
            return Err(Refused::NotOne);
        }
        let after = &text[star + 1..];
        let domain = after.split_once('.').and_then(|(_, d)| Name::new(d));
        let domain = domain
            .filter(|d| !dns::shared_by_many(d))
            .ok_or(Refused::TooMuch)?;
        Ok(Self { text, domain })
    }

    /// Names under any name it fits too: it starts with `*.`.
    fn deep(&self) -> bool {
        self.text.starts_with("*.")
    }

    /// The parts a name is matched against, the leading `*.` left out.
    fn parts(&self) -> impl DoubleEndedIterator<Item = Part<'_>> {
        let parts = self.text.strip_prefix("*.").unwrap_or(&self.text);
        parts.split('.').map(Part)
    }

    /// The domain every name it fits is under: acme.example.
    pub fn domain(&self) -> &Name {
        &self.domain
    }

    /// The letters and dots that must be there: how closely it fits a name,
    /// counted as `*.name`'s domain is.
    pub fn letters(&self) -> usize {
        let fixed = self.text.strip_prefix("*.").unwrap_or(&self.text);
        fixed.replace('*', "").len()
    }

    pub fn fits(&self, name: &Name) -> bool {
        let parts = self.parts().count();
        let labels = name.as_str().split('.').count();
        let count_fits = if self.deep() {
            labels > parts
        } else {
            labels == parts
        };
        let mut from_the_end = self.parts().rev().zip(name.as_str().rsplit('.'));
        count_fits && from_the_end.all(|(part, label)| part.fits(label))
    }
}

/// One part of a pattern, where `*` stands for any letters, none too.
#[derive(Debug, Clone, Copy)]
struct Part<'a>(&'a str);

impl Part<'_> {
    /// One part of a name fits it.
    fn fits(self, label: &str) -> bool {
        let Some((head, last)) = self.0.rsplit_once('*') else {
            return self.0 == label;
        };
        let (first, middle) = head.split_once('*').unwrap_or((head, ""));
        let Some(mut rest) = label.strip_prefix(first) else {
            return false;
        };
        for piece in middle.split('*') {
            let Some(at) = rest.find(piece) else {
                return false;
            };
            rest = &rest[at + piece.len()..];
        }
        rest.ends_with(last)
    }
}

impl fmt::Display for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern(text: &str) -> Pattern {
        Pattern::new(text).unwrap()
    }

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    #[test]
    fn a_star_stands_for_letters_of_its_own_part() {
        let ppt = "*ppt*.acme.example";
        for host in [
            "ppt.acme.example",
            "ppt-portal.acme.example",
            "myppt2.acme.example",
        ] {
            assert!(pattern(ppt).fits(&name(host)), "{host}");
        }
        for host in [
            "api.ppt-portal.acme.example",
            "pt.acme.example",
            "ppt.acme.example.evil",
            "ppt.globex.example",
        ] {
            assert!(!pattern(ppt).fits(&name(host)), "{host}");
        }
        assert!(pattern("api.*.acme.example").fits(&name("api.dev.acme.example")));
        assert!(!pattern("api.*.acme.example").fits(&name("api.x.dev.acme.example")));
        assert!(pattern("db-*-ro.acme.example").fits(&name("db-orders-ro.acme.example")));
        assert!(!pattern("db-*-ro.acme.example").fits(&name("db-orders-rw.acme.example")));
        assert!(pattern("a*b*c.acme.example").fits(&name("abc.acme.example")));
        assert!(!pattern("a*b*c.acme.example").fits(&name("acb.acme.example")));
    }

    #[test]
    fn a_star_in_front_takes_the_names_under_too() {
        let deep = "*.*ppt*.acme.example";
        assert!(pattern(deep).fits(&name("api.ppt-portal.acme.example")));
        assert!(pattern(deep).fits(&name("v2.api.ppt-portal.acme.example")));
        assert!(
            !pattern(deep).fits(&name("ppt-portal.acme.example")),
            "not itself"
        );
    }

    #[test]
    fn what_covers_too_much_or_isnt_a_pattern_is_refused() {
        for wide in [
            "*",
            "*.*",
            "*.*.example",
            "dev.*.example",
            "*ppt*.example",
            "*ppt*.co.uk",
        ] {
            assert_eq!(Pattern::new(wide), Err(Refused::TooMuch), "{wide}");
        }
        for not_one in [
            "acme.example",
            "*.acme.example",
            "*ppt*..acme.example",
            "*p pt.acme.example",
        ] {
            assert_eq!(Pattern::new(not_one), Err(Refused::NotOne), "{not_one}");
        }
        assert_eq!(
            pattern("*PPT*.Acme.Example.").to_string(),
            "*ppt*.acme.example"
        );
        assert_eq!(
            pattern("*ppt*.dev.acme.example").domain().as_str(),
            "dev.acme.example"
        );
        assert_eq!(pattern("*ppt*.dev.acme.example").letters(), 20);
    }
}
