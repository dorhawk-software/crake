//! What a container's client asks, read from its last line
//! (design/proposals/client-asks.html, A, chosen 2026-12-06): a few
//! questions Crake recognises are asked in its own words; anything else
//! as the client wrote it. Read in this order: a line that fits two
//! ("Your password expires. Change it now? [y/N]") is the first.

/// A question of the client's, as Crake asks it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// openconnect's question about a gateway certificate it couldn't
    /// verify: Trust it this time, Show the certificate.
    Certificate,
    /// A yes-or-no question, without its form ("End it and continue?").
    YesNo(YesNo),
    /// A secret, in dots; the field named for the word matched.
    Secret(SecretKind),
    /// A username.
    Username,
    /// Anything else: asked as the client wrote it.
    Other,
}

/// A yes-or-no question: its words, what each answer sends, and the
/// client's default (its form's capital letter).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YesNo {
    // practices-allow types: the client's own question, shown quoted
    pub question: String,
    pub form: Form,
    /// The answer the client takes when none is typed.
    pub default: Option<Answer>,
}

/// How a yes-or-no question is answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// `y` and `n`: `[y/N]`, `(y/n)`.
    Letters,
    /// `yes` and `no`: `(yes/no)`, `[yes/no]`.
    Words,
}

/// One of a yes-or-no question's answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
}

/// The word a secret was asked by, and the field's name for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretKind {
    Password,
    Pin,
    Passphrase,
    /// A passcode or a one-time password: Crake's own cards say "a code".
    Code,
    Secret,
}

impl SecretKind {
    /// Each, a code's words looked for first.
    const ALL: [Self; 5] = [
        Self::Code,
        Self::Password,
        Self::Passphrase,
        Self::Pin,
        Self::Secret,
    ];

    /// The word in a client's line that asks for it.
    fn word(self) -> &'static str {
        match self {
            Self::Password => "password",
            Self::Pin => "pin",
            Self::Passphrase => "passphrase",
            Self::Code => "passcode",
            Self::Secret => "secret",
        }
    }

    /// The field's label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Password => "Password",
            Self::Pin => "PIN",
            Self::Passphrase => "Passphrase",
            Self::Code => "Code",
            Self::Secret => "Secret",
        }
    }
}

impl Asked {
    /// Answered in dots.
    pub fn secret(&self) -> bool {
        matches!(self, Self::Secret(_))
    }

    /// The field's label: what it asks for, or "Your answer".
    pub fn label(&self) -> &'static str {
        match self {
            Self::Secret(kind) => kind.label(),
            Self::Username => "Username",
            _ => super::relay::ANSWER,
        }
    }
}

impl Form {
    /// What `answer` sends the client.
    pub fn sends(self, answer: Answer) -> &'static str {
        match (self, answer) {
            (Self::Letters, Answer::Yes) => "y",
            (Self::Letters, Answer::No) => "n",
            (Self::Words, Answer::Yes) => "yes",
            (Self::Words, Answer::No) => "no",
        }
    }
}

/// openconnect's certificate question, word for word (openconnect 9).
const CERTIFICATE: &str = "Enter 'yes' to accept, 'no' to abort; anything else to view:";

/// The usernames' lines, lowercased, without their colon.
const USERNAMES: [&str; 4] = ["username", "user name", "user", "login"];

/// The client's question in its line, the one it's waiting on.
pub fn asked(line: &str) -> Asked {
    let line = line.trim();
    // practices-allow types: openconnect's own words, matched as it writes them
    if line == CERTIFICATE {
        return Asked::Certificate;
    }
    if let Some(yes_no) = yes_no(line) {
        return Asked::YesNo(yes_no);
    }
    if let Some(kind) = secret_kind(line) {
        return Asked::Secret(kind);
    }
    let bare = line.trim_end_matches(':').trim().to_lowercase();
    if USERNAMES.contains(&bare.as_str()) {
        return Asked::Username;
    }
    Asked::Other
}

/// A line ending in a yes-or-no form.
fn yes_no(line: &str) -> Option<YesNo> {
    let (question, form) = line.rsplit_once(' ')?;
    let inner = form
        .strip_prefix('[')
        .and_then(|f| f.strip_suffix(']'))
        .or_else(|| form.strip_prefix('(').and_then(|f| f.strip_suffix(')')))?;
    let (yes, no) = inner.split_once('/')?;
    let form = match (yes.to_lowercase().as_str(), no.to_lowercase().as_str()) {
        ("y", "n") => Form::Letters,
        ("yes", "no") => Form::Words,
        _ => return None,
    };
    let capital = |s: &str| s.chars().all(|c| c.is_ascii_uppercase());
    let default = match (capital(yes), capital(no)) {
        (true, false) => Some(Answer::Yes),
        (false, true) => Some(Answer::No),
        _ => None,
    };
    Some(YesNo {
        question: question.trim().to_owned(),
        form,
        default,
    })
}

/// A secret's word in the line, the most specific first.
fn secret_kind(line: &str) -> Option<SecretKind> {
    let lower = line.to_lowercase();
    // practices-allow types: the client's line, in words
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphanumeric()).collect();
    let has = |w: &str| words.contains(&w);
    if lower.contains("one-time password") {
        return Some(SecretKind::Code);
    }
    SecretKind::ALL.into_iter().find(|kind| has(kind.word()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openconnect_s_certificate_question_is_recognised_word_for_word() {
        assert_eq!(asked(CERTIFICATE), Asked::Certificate);
        assert_eq!(
            asked("Enter 'yes' to accept, 'no' to abort; anything else to view: "),
            Asked::Certificate
        );
    }

    #[test]
    fn a_yes_or_no_question_keeps_its_words_and_its_default() {
        let Asked::YesNo(q) = asked("End it and continue? [y/N]") else {
            panic!("a yes-or-no question");
        };
        assert_eq!(q.question, "End it and continue?");
        assert_eq!(q.default, Some(Answer::No));
        assert_eq!(q.form.sends(Answer::Yes), "y");
        let Asked::YesNo(q) = asked("Save it? (yes/no)") else {
            panic!("a yes-or-no question");
        };
        assert_eq!((q.form.sends(Answer::No), q.default), ("no", None));
        let Asked::YesNo(q) = asked("Go on [Y/n]") else {
            panic!("a yes-or-no question");
        };
        assert_eq!(q.default, Some(Answer::Yes));
        // A form first: the line is a question, not a secret.
        assert!(matches!(
            asked("Your password expires in 3 days. Change it now? [y/N]"),
            Asked::YesNo(_)
        ));
        // Not a form: [1/2], (maybe/no), a form not at the end.
        for other in ["Pick [1/2]", "Sure? (maybe/no)", "[y/n] to go on"] {
            assert_eq!(asked(other), Asked::Other, "{other}");
        }
    }

    #[test]
    fn a_secret_is_named_for_its_word() {
        let named = |line| match asked(line) {
            Asked::Secret(kind) => kind.label(),
            other => panic!("{line}: {other:?}"),
        };
        assert_eq!(named("Password:"), "Password");
        assert_eq!(named("Enter PIN: "), "PIN");
        assert_eq!(named("Passphrase for key:"), "Passphrase");
        assert_eq!(named("passcode>"), "Code");
        assert_eq!(named("One-time password:"), "Code");
        assert_eq!(named("Your secret?"), "Secret");
        // A code typed from an app isn't a secret: it shows as typed.
        assert_eq!(asked("Enter your 6-digit OTP:"), Asked::Other);
    }

    #[test]
    fn a_username_is_its_line_alone() {
        for line in ["Username:", "User name:", "User: ", "login:"] {
            assert_eq!(asked(line), Asked::Username, "{line}");
        }
        // A sentence about a user isn't the question for one.
        assert_eq!(asked("Pick a user group:"), Asked::Other);
        assert_eq!(asked("GROUP: [a|b]:"), Asked::Other);
    }
}
