//! The command that signs a container's VPN client in (decided I,
//! design/proposals/another-machine-sign-in.html): typed by the person in
//! New tunnel, kept in their own settings, run by the app in the container
//! as arguments, never through a shell. Quotes keep spaces in a word, as a
//! terminal would: `vpn connect "Nordbank Remote"` is three words.

/// The longest command kept, in characters.
pub const LONGEST: usize = 400;

/// A command as the person typed it, split into words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command(pub Vec<Word>);

/// One word of a command, quotes taken off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word(pub String);

/// Why a command can't be kept, said to the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Over `LONGEST` characters.
    TooLong,
    /// More than one line, or a character no terminal types.
    NotOneLine,
    /// A quote opened and never closed.
    Unclosed,
}

impl Refused {
    pub fn said(self) -> &'static str {
        match self {
            Self::TooLong => "The command is longer than Crake keeps (400 characters).",
            Self::NotOneLine => "The command is one line, as you\u{2019}d type it in a terminal.",
            Self::Unclosed => "A quote in the command is never closed.",
        }
    }
}

impl Command {
    /// `typed` split into words: none when it's empty.
    // practices-allow types: the command as the person typed it
    pub fn read(typed: &str) -> Result<Option<Self>, Refused> {
        let typed = typed.trim();
        if typed.chars().count() > LONGEST {
            return Err(Refused::TooLong);
        }
        if typed.chars().any(char::is_control) {
            return Err(Refused::NotOneLine);
        }
        let words = split(typed)?;
        Ok((!words.is_empty()).then_some(Self(words)))
    }
}

/// Words apart where there's a space outside quotes; `'…'` keeps all,
/// `"…"` keeps all but a backslash before `"` or `\`, and outside quotes a
/// backslash keeps the next character.
// practices-allow types: the command as the person typed it
fn split(typed: &str) -> Result<Vec<Word>, Refused> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut chars = typed.chars();
    while let Some(c) = chars.next() {
        match c {
            ' ' => words.extend(word.take().map(Word)),
            '\'' => word
                .get_or_insert_default()
                .push_str(&quoted(&mut chars, '\'')?),
            '"' => word
                .get_or_insert_default()
                .push_str(&quoted(&mut chars, '"')?),
            '\\' => word.get_or_insert_default().extend(chars.next()),
            other => word.get_or_insert_default().push(other),
        }
    }
    words.extend(word.map(Word));
    Ok(words)
}

/// What's between a quote and its closing one.
fn quoted(chars: &mut std::str::Chars<'_>, quote: char) -> Result<String, Refused> {
    let mut kept = String::new();
    loop {
        match chars.next() {
            None => return Err(Refused::Unclosed),
            Some(c) if c == quote => return Ok(kept),
            Some('\\') if quote == '"' => match chars.next() {
                Some(next @ ('"' | '\\')) => kept.push(next),
                Some(next) => {
                    kept.push('\\');
                    kept.push(next);
                }
                None => return Err(Refused::Unclosed),
            },
            Some(c) => kept.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // practices-allow types: a test's words
    fn words(typed: &str) -> Vec<String> {
        Command::read(typed)
            .unwrap()
            .map(|c| c.0.into_iter().map(|w| w.0).collect())
            .unwrap_or_default()
    }

    #[test]
    fn words_are_apart_where_a_terminal_would_part_them() {
        assert_eq!(words("nbvpn connect"), ["nbvpn", "connect"]);
        assert_eq!(words("  vpn   -s  connect  "), ["vpn", "-s", "connect"]);
        assert_eq!(
            words(r#"vpn connect "Nordbank Remote" 'a b'c"#),
            ["vpn", "connect", "Nordbank Remote", "a bc"]
        );
        assert_eq!(words(r#"say "a \"b\" \\ \n""#), ["say", r#"a "b" \ \n"#]);
        assert_eq!(words(r"say a\ b \'"), ["say", "a b", "'"]);
        assert_eq!(words(r#"say "" x"#), ["say", "", "x"]);
        assert!(words("   ").is_empty());
    }

    #[test]
    fn what_no_terminal_line_holds_is_refused() {
        assert_eq!(Command::read("vpn \"connect"), Err(Refused::Unclosed));
        assert_eq!(Command::read("vpn 'connect"), Err(Refused::Unclosed));
        assert_eq!(Command::read("vpn \"connect\\"), Err(Refused::Unclosed));
        assert_eq!(Command::read("vpn\nconnect"), Err(Refused::NotOneLine));
        assert_eq!(Command::read("vpn\tconnect"), Err(Refused::NotOneLine));
        assert_eq!(
            Command::read(&"x".repeat(LONGEST + 1)),
            Err(Refused::TooLong)
        );
        assert!(Command::read(&"x".repeat(LONGEST)).unwrap().is_some());
        for refused in [Refused::TooLong, Refused::NotOneLine, Refused::Unclosed] {
            assert!(refused.said().ends_with('.'));
        }
    }
}
