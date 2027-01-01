//! A pattern of names (`*ppt*.acme.example`, `**.acme.example`): a `*`
//! stands for one part of a name, or for letters within one part, never
//! for a dot; `**`, a whole part, stands for any number of parts, none
//! too. So `*ppt*.acme.example` takes ppt-portal.acme.example, not
//! api.ppt-portal.acme.example; `**.*ppt*.acme.example` takes both, and
//! `**.acme.example` takes acme.example and every name under it. The parts
//! after the last star are a company's own domain: `*.example` and
//! `dev.*.com` cover too much. Decided by the user: one level for `*`
//! (2026-12-01), `**` for any depth and `*` one part everywhere, `*.name`
//! included (2026-12-02; until then `*.name` meant any depth).

use std::fmt;

use crate::added::Name;
use crate::dns;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pattern {
    /// As written: lower case, no trailing dot.
    text: String,
    /// The domain after its last star: acme.example.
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
    /// A text with a star, `**` only as a whole part, after its last star a
    /// company's own domain.
    pub fn new(text: &str) -> Result<Self, Refused> {
        let pattern = Self::read(text)?;
        if dns::shared_by_many(&pattern.domain) {
            return Err(Refused::TooMuch);
        }
        Ok(pattern)
    }

    /// As `new`, a domain shared by many (`**.co.uk`) taken too: in a list
    /// of what never goes through, or IT's scope, a wide one is theirs.
    fn read(text: &str) -> Result<Self, Refused> {
        let text = dns::normalize(text);
        let parts = || text.split('.').map(Part::of);
        let filled = parts().map(Part::filled).collect::<Vec<_>>().join(".");
        if !parts().any(Part::stars) || parts().any(Part::split_two) || !dns::valid_domain(&filled)
        {
            return Err(Refused::NotOne);
        }
        let fixed = parts().rev().take_while(|p| !p.stars()).count();
        let domain = text.split('.').skip(parts().count() - fixed);
        let domain = Name::new(&domain.collect::<Vec<_>>().join(".")).ok_or(Refused::TooMuch)?;
        Ok(Self { text, domain })
    }

    fn parts(&self) -> impl Iterator<Item = Part<'_>> {
        self.text.split('.').map(Part::of)
    }

    /// The domain every name it fits is under, or is: acme.example.
    pub fn domain(&self) -> &Name {
        &self.domain
    }

    /// The letters and dots it fixes: how closely it fits a name. One part
    /// fixes the dot after it; any number of parts fixes nothing.
    pub fn letters(&self) -> usize {
        let fixed = self.parts().map(|p| match p {
            Part::Any => 0,
            Part::One(glob) => glob.0.replace('*', "").len() + 1,
        });
        fixed.sum::<usize>() - 1
    }

    pub fn fits(&self, name: &Name) -> bool {
        let parts: Vec<Part<'_>> = self.parts().collect();
        let labels: Vec<Label<'_>> = name.as_str().split('.').map(Label).collect();
        fits_from(&parts, &labels)
    }
}

/// A list's entry (IT's scope, the never list, "Only what I list"): a
/// name, or a pattern of names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    Name(Name),
    Like(Pattern),
}

impl Entry {
    /// None for what is neither.
    pub fn read(text: &str) -> Option<Self> {
        if text.contains('*') {
            return Pattern::read(text).ok().map(Self::Like);
        }
        Name::new(text).map(Self::Name)
    }

    /// `name` is it, or fits it.
    pub fn takes(&self, name: &str) -> bool {
        let Some(name) = Name::new(name) else {
            return false;
        };
        match self {
            Self::Name(own) => *own == name,
            Self::Like(pattern) => pattern.fits(&name),
        }
    }

    /// The name itself, or the domain every name its pattern fits is under.
    pub fn domain(&self) -> &Name {
        match self {
            Self::Name(name) => name,
            Self::Like(pattern) => pattern.domain(),
        }
    }

    /// Some name at or under `domain` may be one it takes.
    pub fn meets(&self, domain: &Name) -> bool {
        let own = self.domain();
        at_or_under(own, domain) || at_or_under(domain, own)
    }

    /// It takes every name at and under `domain`: `**.acme.example` for
    /// acme.example or dev.acme.example.
    pub fn takes_all_of(&self, domain: &Name) -> bool {
        let Self::Like(pattern) = self else {
            return false;
        };
        let all = pattern
            .text
            .strip_prefix("**.")
            .is_some_and(|d| !d.contains('*'));
        all && at_or_under(domain, &pattern.domain)
    }
}

/// `a` is `b`, or a name under it.
fn at_or_under(a: &Name, b: &Name) -> bool {
    a == b || a.as_str().ends_with(&format!(".{b}"))
}

impl fmt::Display for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(name) => write!(f, "{name}"),
            Self::Like(pattern) => write!(f, "{pattern}"),
        }
    }
}

/// `parts` fit `labels`, from the first of each.
fn fits_from(parts: &[Part<'_>], labels: &[Label<'_>]) -> bool {
    let Some((part, rest)) = parts.split_first() else {
        return labels.is_empty();
    };
    match part {
        Part::Any => (0..=labels.len()).any(|skip| fits_from(rest, &labels[skip..])),
        Part::One(glob) => labels
            .split_first()
            .is_some_and(|(label, more)| glob.fits(*label) && fits_from(rest, more)),
    }
}

/// One part of a pattern, where it stands in a name.
#[derive(Debug, Clone, Copy)]
enum Part<'a> {
    /// `**`: any number of parts, none too.
    Any,
    /// `*ppt*`, `api`: one part, a `*` for any letters in it.
    One(Glob<'a>),
}

impl<'a> Part<'a> {
    fn of(text: &'a str) -> Self {
        match text {
            // practices-allow types: the pattern's own text, read into parts here once
            "**" => Self::Any,
            one => Self::One(Glob(one)),
        }
    }

    /// It holds a star.
    fn stars(self) -> bool {
        match self {
            Self::Any => true,
            Self::One(glob) => glob.0.contains('*'),
        }
    }

    /// `**` with letters beside it (`**ppt`): it stands for whole parts only.
    fn split_two(self) -> bool {
        matches!(self, Self::One(glob) if glob.0.contains("**"))
    }

    /// With a letter for each star: is the rest a name's part?
    fn filled(self) -> String {
        match self {
            Self::Any => "x".to_owned(),
            Self::One(glob) => glob.0.replace('*', "x"),
        }
    }
}

/// One part of a pattern, a `*` standing for any letters, none too.
#[derive(Debug, Clone, Copy)]
struct Glob<'a>(&'a str);

/// One part of a name: `ppt-portal` of ppt-portal.acme.example.
#[derive(Debug, Clone, Copy)]
struct Label<'a>(&'a str);

impl Glob<'_> {
    fn fits(self, label: Label<'_>) -> bool {
        let Some((head, last)) = self.0.rsplit_once('*') else {
            return self.0 == label.0;
        };
        let (first, middle) = head.split_once('*').unwrap_or((head, ""));
        let Some(mut rest) = label.0.strip_prefix(first) else {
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
    fn two_stars_stand_for_any_number_of_parts_none_too() {
        let all = "**.acme.example";
        for host in ["acme.example", "api.acme.example", "a.b.acme.example"] {
            assert!(pattern(all).fits(&name(host)), "{host}");
        }
        assert!(!pattern(all).fits(&name("acme.example.evil")));
        assert!(!pattern(all).fits(&name("notacme.example")));
        let deep = "**.*ppt*.acme.example";
        for host in [
            "ppt-portal.acme.example",
            "api.ppt-portal.acme.example",
            "v2.api.ppt-portal.acme.example",
        ] {
            assert!(pattern(deep).fits(&name(host)), "{host}");
        }
        assert!(!pattern(deep).fits(&name("api.acme.example")));
        let middle = "api.**.acme.example";
        assert!(pattern(middle).fits(&name("api.acme.example")));
        assert!(pattern(middle).fits(&name("api.x.dev.acme.example")));
        assert!(!pattern(middle).fits(&name("web.dev.acme.example")));
    }

    #[test]
    fn one_star_in_front_is_one_part() {
        let one = "*.acme.example";
        assert!(pattern(one).fits(&name("api.acme.example")));
        assert!(!pattern(one).fits(&name("a.b.acme.example")));
        assert!(!pattern(one).fits(&name("acme.example")));
    }

    #[test]
    fn what_covers_too_much_or_isnt_a_pattern_is_refused() {
        for wide in [
            "*",
            "**",
            "*.*",
            "*.com",
            "**.co.uk",
            "*.*.example",
            "dev.*.example",
            "*ppt*.example",
            "*ppt*.co.uk",
        ] {
            assert_eq!(Pattern::new(wide), Err(Refused::TooMuch), "{wide}");
        }
        for not_one in [
            "acme.example",
            "*ppt*..acme.example",
            "*p pt.acme.example",
            "**ppt.acme.example",
            "a**.acme.example",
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
        assert_eq!(
            pattern("**.api.acme.example").domain().as_str(),
            "api.acme.example"
        );
    }

    /// Of two that fit, the one fixing more letters is closer; one part is
    /// closer than any number of them.
    #[test]
    fn the_more_it_fixes_the_closer_it_fits() {
        let letters = |text| pattern(text).letters();
        assert!(letters("*ppt*.acme.example") > letters("*.acme.example"));
        assert!(letters("*.acme.example") > letters("**.acme.example"));
        assert!(letters("**.dev.acme.example") > letters("*.acme.example"));
    }
}
