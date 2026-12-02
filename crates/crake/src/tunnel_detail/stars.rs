//! The line under "Add a host" (design/proposals/patterns.html, option A,
//! picked by the user on 2026-12-02): what `**.` does until a star is
//! typed, then what that star does, with what was typed and names made
//! from it. A `*` stays within one part of a name; `**`, a whole part,
//! stands for any number of parts (craked's `pattern.rs`). Whether craked
//! takes it is craked's to say, in red, once it's sent; this line only
//! reads the shape.

/// What is in the field.
#[derive(Clone, Copy)]
pub(super) struct Typed<'a>(pub(super) &'a str);

/// The tunnel's own domain (`acme.internal`).
#[derive(Clone, Copy)]
pub(super) struct Domain<'a>(pub(super) &'a str);

/// The first two numbers of the tunnel's network (`10.40`).
#[derive(Clone, Copy)]
pub(super) struct Net<'a>(pub(super) &'a str);

/// The two rules, said the same each time.
#[derive(Clone, Copy)]
enum Rule {
    One,
    Two,
}

impl Rule {
    fn says(self) -> &'static str {
        match self {
            Self::One => "A star (*) stays within one part of a name",
            Self::Two => "Two stars (**) stand for any number of parts",
        }
    }
}

/// The common words a star stands for in a made-up name.
#[derive(Clone, Copy)]
enum Word {
    /// A whole part at the front: api.acme.internal.
    Front,
    /// A whole part further in: api.eu.acme.internal.
    Inner,
    /// Letters before others: orders-db.
    Before,
    /// Letters after others: ppt-web.
    After,
    /// Letters between others: git.
    Between,
}

impl Word {
    fn text(self) -> &'static str {
        match self {
            Self::Front => "api",
            Self::Inner => "eu",
            Self::Before => "orders",
            Self::After => "web",
            Self::Between => "i",
        }
    }
}

/// Where a part stands in the name.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    First,
    Later,
}

impl Place {
    fn word(self) -> Word {
        match self {
            Self::First => Word::Front,
            Self::Later => Word::Inner,
        }
    }
}

/// The fewest parts a company's own domain has after the last star.
const DOMAIN_PARTS: usize = 2;

/// The line for what is typed, under a tunnel whose names end in
/// `domain` and whose network starts with `net`.
pub(super) fn line(typed: Typed, domain: Domain, net: Net) -> String {
    let (typed, domain, net) = (typed.0.trim(), domain.0, net.0);
    if !typed.contains('*') {
        return format!(
            "**.{domain} takes {domain} and every name under it, {net}.0.0/16 a network."
        );
    }
    let Some(shape) = Shape::read(Typed(typed)) else {
        return format!(
            "{}; two stars (**) stand for any number of parts.",
            Rule::One.says()
        );
    };
    if shape.parts.iter().any(|p| p.is_two()) {
        shape.any_number()
    } else {
        shape.one_part()
    }
}

/// One part of a typed name, between dots.
#[derive(Clone, Copy)]
struct Part<'a>(&'a str);

impl Part<'_> {
    /// `**`, a part of its own.
    fn is_two(self) -> bool {
        // practices-allow types: the one spelling of a part that stands for any number
        self.0 == "**"
    }

    /// `*`, a part of its own.
    fn is_one(self) -> bool {
        // practices-allow types: the one spelling of a whole part's star
        self.0 == "*"
    }

    fn starred(self) -> bool {
        self.0.contains('*')
    }

    fn fine(self) -> bool {
        !self.0.is_empty()
            && self
                .0
                .chars()
                .all(|c| c.is_alphanumeric() || "-_*".contains(c))
            && (!self.0.contains("**") || self.is_two())
    }

    /// The part with each star filled with a common word.
    fn filled(self, place: Place) -> String {
        if self.is_one() {
            return place.word().text().to_owned();
        }
        let mut out = String::new();
        let mut rest = self.0;
        while let Some((before, after)) = rest.split_once('*') {
            out.push_str(before);
            out.push_str(&self.star(Around { before, after }));
            rest = after;
        }
        out.push_str(rest);
        out
    }

    /// What one star stands for, with what is around it in its part.
    fn star(self, around: Around) -> String {
        let Around { before, after } = around;
        // Nothing before it: the star starts the part (no two stars meet
        // within a part, `fine`).
        let first = before.is_empty();
        match (first, after.is_empty()) {
            // `*ppt*`: the star at the end stands for the letters.
            (true, false) if self.0.ends_with('*') => String::new(),
            (true, _) => {
                let dash = if after.starts_with('-') { "" } else { "-" };
                format!("{}{dash}", Word::Before.text())
            }
            (false, true) => {
                let dash = if before.ends_with('-') { "" } else { "-" };
                format!("{dash}{}", Word::After.text())
            }
            (false, false) => Word::Between.text().to_owned(),
        }
    }
}

/// The letters before a star in its part (up to an earlier star), and all
/// after it.
#[derive(Clone, Copy)]
struct Around<'a> {
    // practices-allow types: letters of one part, taken apart here only
    before: &'a str,
    // practices-allow types: letters of one part, taken apart here only
    after: &'a str,
}

/// A pattern craked would read: parts with letters and stars, `**` only
/// as a whole part, and a domain after the last star.
struct Shape<'a> {
    typed: Typed<'a>,
    parts: Vec<Part<'a>>,
}

impl<'a> Shape<'a> {
    fn read(typed: Typed<'a>) -> Option<Self> {
        let parts: Vec<Part<'a>> = typed.0.split('.').map(Part).collect();
        let last = parts.iter().rposition(|p| p.starred())?;
        let domain = &parts[last + 1..];
        let named = domain
            .last()
            .is_some_and(|l| l.0.chars().any(char::is_alphabetic));
        let fine = parts.iter().all(|p| p.fine());
        (fine && domain.len() >= DOMAIN_PARTS && named).then_some(Self { typed, parts })
    }

    /// The parts after the first, when none has a star: the domain a star
    /// in front stands before.
    fn fixed_after_first(&self) -> Option<String> {
        let rest = &self.parts[1..];
        (!rest.iter().any(|p| p.starred()))
            .then(|| rest.iter().map(|p| p.0).collect::<Vec<_>>().join("."))
    }

    /// Only `**` in front, the rest fixed: that domain and every name
    /// under it. Otherwise names made from it, and one deeper.
    fn any_number(&self) -> String {
        let (typed, two) = (self.typed.0, Rule::Two.says());
        // The rest fixed: the `**` there is, is in front.
        if let Some(domain) = self.fixed_after_first() {
            return format!("{two}: {typed} takes {domain} and every name under it.");
        }
        let like = self.made(false);
        let such = self.made(true);
        format!("{two}: {typed} takes names like {like} and every name under them, such as {such}.")
    }

    /// One star or more, each within its part: names made from it, not
    /// one part deeper, and how to write those too.
    fn one_part(&self) -> String {
        let (typed, one) = (self.typed.0, Rule::One.says());
        let like = self.made(false);
        let deeper = if like.starts_with(Word::Front.text()) {
            Word::Inner
        } else {
            Word::Front
        };
        let start = format!(
            "{one}: {typed} takes names like {like}, not {}.{like}.",
            deeper.text()
        );
        if let Some(domain) = self.fixed_after_first().filter(|_| self.parts[0].is_one()) {
            return format!("{start} For {domain} and every name under it, write **.{domain}.");
        }
        format!("{start} For those and every name under them, write **.{typed}.")
    }

    /// A name made from the pattern; a `**` is left out, or with `deeper`
    /// stands for one part.
    fn made(&self, deeper: bool) -> String {
        let mut out = String::new();
        for (at, part) in self.parts.iter().enumerate() {
            let place = if at == 0 { Place::First } else { Place::Later };
            let text = match (part.is_two(), deeper) {
                (true, false) => continue,
                (true, true) => place.word().text().to_owned(),
                (false, _) => part.filled(place),
            };
            if !out.is_empty() {
                out.push('.');
            }
            out.push_str(&text);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{Domain, Net, Typed, line};

    fn said(typed: Typed) -> String {
        line(typed, Domain("acme.internal"), Net("10.40"))
    }

    /// A name made from a pattern, as the line shows it.
    struct Made<'a>(&'a str);

    fn made(typed: Typed, like: Made) {
        let s = said(typed);
        assert!(
            s.contains(&format!("names like {},", like.0)),
            "{}: {s}",
            typed.0
        );
    }

    #[test]
    fn with_no_star_it_says_what_two_stars_do() {
        for typed in ["", "wiki.acme.internal", "10.40.1.12"] {
            assert_eq!(
                said(Typed(typed)),
                "**.acme.internal takes acme.internal and every name under it, 10.40.0.0/16 a network.",
                "{typed}"
            );
        }
    }

    #[test]
    fn a_star_alone_or_not_yet_a_pattern_gets_the_rule() {
        let rule = "A star (*) stays within one part of a name; two stars (**) stand for any number of parts.";
        for typed in [
            "*",
            "*ppt*",
            "*.ac",
            "*.com",
            "**ppt.acme.internal",
            "*..acme.internal",
        ] {
            assert_eq!(said(Typed(typed)), rule, "{typed}");
        }
    }

    #[test]
    fn one_star_in_front_says_how_to_take_every_name() {
        assert_eq!(
            said(Typed("*.acme.internal")),
            "A star (*) stays within one part of a name: *.acme.internal takes names like \
             api.acme.internal, not eu.api.acme.internal. For acme.internal and every name \
             under it, write **.acme.internal."
        );
    }

    #[test]
    fn letters_and_stars_are_filled_with_common_words() {
        assert_eq!(
            said(Typed("*ppt*.acme.internal")),
            "A star (*) stays within one part of a name: *ppt*.acme.internal takes names like \
             ppt-web.acme.internal, not api.ppt-web.acme.internal. For those and every name \
             under them, write **.*ppt*.acme.internal."
        );
        made(Typed("*-db.acme.internal"), Made("orders-db.acme.internal"));
        made(Typed("*db.acme.internal"), Made("orders-db.acme.internal"));
        made(Typed("ppt*.acme.internal"), Made("ppt-web.acme.internal"));
        made(Typed("ppt-*.acme.internal"), Made("ppt-web.acme.internal"));
        made(Typed("g*t.acme.internal"), Made("git.acme.internal"));
        made(Typed("api.*.acme.internal"), Made("api.eu.acme.internal"));
    }

    #[test]
    fn two_stars_say_any_number_of_parts() {
        assert_eq!(
            said(Typed("**.*ppt*.acme.internal")),
            "Two stars (**) stand for any number of parts: **.*ppt*.acme.internal takes names \
             like ppt-web.acme.internal and every name under them, such as \
             api.ppt-web.acme.internal."
        );
        assert_eq!(
            said(Typed("**.acme.internal")),
            "Two stars (**) stand for any number of parts: **.acme.internal takes acme.internal \
             and every name under it."
        );
        assert_eq!(
            said(Typed("api.**.acme.internal")),
            "Two stars (**) stand for any number of parts: api.**.acme.internal takes names like \
             api.acme.internal and every name under them, such as api.eu.acme.internal."
        );
    }
}
