//! The relay's reading of a client's terminal, and a run against a fake
//! docker (a shell script): nothing here touches this computer's Docker.

use super::*;

// practices-allow types: what a client wrote on its terminal, as bytes
fn screen(bytes: &[u8]) -> Screen {
    let mut s = Screen::default();
    s.add(bytes);
    s
}

#[test]
fn the_client_s_words_read_as_its_terminal_shows_them() {
    let s = screen(b"Nordbank remote access\r\nUser: ");
    assert_eq!(s.shown(), "Nordbank remote access\nUser: ");
    assert_eq!(s.last_line(), "User: ");
    // Colours and the cursor's moves are dropped; a title (OSC) too.
    let s = screen(b"\x1b[1;32mConnected\x1b[0m\r\n\x1b]0;vpn\x07\x1b[?25lDone\x1b=");
    assert_eq!(s.shown(), "Connected\nDone");
    // A spinner writes over its line; a backspace takes one back.
    let s = screen(b"Signing in |\rSigning in /\rSigned in.  \r\nPIN: 12\x083");
    assert_eq!(s.shown(), "Signed in.  \nPIN: 13");
    // Read in pieces, a sequence split between them is still dropped.
    let mut s = Screen::default();
    s.add(b"a\x1b[3");
    s.add(b"1mb");
    assert_eq!(s.shown(), "ab");
}

#[test]
fn a_page_the_client_opens_is_taken_from_its_terminal() {
    // Crake's stand-in for xdg-open writes it among the client's words.
    let mut s = screen(
        b"Opening your browser\r\n\x1b]7301;page;https://login.nordbank.example/sso?s=1\x07Waiting",
    );
    assert_eq!(s.shown(), "Opening your browser\nWaiting");
    let page = s.page().expect("the page");
    assert_eq!(page.address(), "https://login.nordbank.example/sso?s=1");
    assert_eq!(s.page(), None, "taken once");
    // Split between two reads, and ended with ESC \ as terminals may.
    let mut s = Screen::default();
    s.add(b"\x1b]7301;page;https://sso.nord");
    s.add(b"bank.example/\x1b\\");
    assert_eq!(
        s.page().map(|p| p.host().to_owned()).as_deref(),
        Some("sso.nordbank.example")
    );
    // Two pages read at once: the first is the one opened.
    let mut s = screen(
        b"\x1b]7301;page;https://login.nordbank.example/\x07\x1b]7301;page;https://elsewhere.example/\x07",
    );
    assert_eq!(
        s.page().map(|p| p.host().to_owned()).as_deref(),
        Some("login.nordbank.example")
    );
    // Another program's sequence, or a page Crake doesn't carry: nothing.
    let mut s = screen(b"\x1b]0;https://a.example/\x07\x1b]7301;page;http://a.example/\x07");
    assert_eq!(s.page(), None);
}

#[test]
fn only_the_last_lines_are_kept() {
    // practices-allow types: a client's many lines
    let many: String = (0..100).map(|i| format!("line {i}\n")).collect();
    let s = screen(many.as_bytes());
    let shown = s.shown();
    assert_eq!(shown.lines().count(), LINES_KEPT - 1);
    // practices-allow types: the client's text, as shown
    assert!(shown.starts_with("line 61\n"), "{shown}");
}

/// What the client said since the last answer, apart from what came
/// before (design/proposals/client-words.html, B): the answered line, its
/// echo on it, is before; a first question has nothing before.
#[test]
fn what_was_said_since_the_last_answer_stands_apart() {
    let mut s = screen(b"Nordbank remote access\r\nUser: ");
    let first = s.words();
    assert_eq!(first.before, "");
    assert_eq!(first.since, "Nordbank remote access\nUser: ");

    s.answered();
    s.add(b"jana\r\nPOST https://vpn.nordbank.example/auth\r\nPassword: ");
    let second = s.words();
    assert_eq!(second.before, "Nordbank remote access\nUser: jana");
    assert_eq!(
        second.since,
        "POST https://vpn.nordbank.example/auth\nPassword: "
    );

    // Answered, and nothing said since but the echo: the line is the question.
    s.answered();
    let third = s.words();
    assert_eq!(third.since, "Password: ");

    // Lines that scroll out of what's kept leave the answer where it was.
    // practices-allow types: a client's many lines
    let early: String = (0..30).map(|i| format!("line {i}\r\n")).collect();
    let mut s = screen(early.as_bytes());
    s.answered();
    // practices-allow types: a client's many lines
    let late: String = (0..19).map(|i| format!("later {i}\r\n")).collect();
    s.add(format!("jana\r\n{late}Code: ").as_bytes());
    let w = s.words();
    assert_eq!(w.before.lines().count(), 20, "{}", w.before);
    assert!(w.before.ends_with("line 29\njana"), "{}", w.before);
    // practices-allow types: the client's text, as shown
    assert!(w.since.starts_with("later 0\n"), "{}", w.since);
    assert!(w.since.ends_with("later 18\nCode: "), "{}", w.since);
}

#[test]
fn a_question_for_a_secret_gets_dots() {
    for asks in ["Password:", "Enter PIN: ", "passcode>", "Your secret?"] {
        assert!(secret(asks), "{asks}");
    }
    for asks in [
        "User:",
        "Enter your 6-digit OTP:",
        "[1] Internal",
        "Spinning",
    ] {
        assert!(!secret(asks), "{asks}");
    }
    let p = prompt(&screen(
        b"Nordbank remote access\r\nUser: jana\r\nPassword: ",
    ));
    assert!(secret_asked(&p.ask));
    assert_eq!(
        words(&p.ask),
        "Nordbank remote access\nUser: jana\nPassword: "
    );
    assert_eq!(p.label, ANSWER);
}

/// A client's question's words.
fn words(ask: &Ask) -> &str {
    match ask {
        Ask::Client { words, .. } => &words.since,
        other => panic!("not the client's question: {other:?}"),
    }
}

/// Whether a client's question is answered in dots.
fn secret_asked(ask: &Ask) -> bool {
    matches!(ask, Ask::Client { secret: true, .. })
}

/// A fake docker that plays a client: asks a user and a password, reads
/// them from its terminal and says what it got (the password's length
/// only), asks once more (what the terminal shows by then is checked),
/// then ends as `$FAKE_END` says.
#[cfg(unix)]
fn fake_docker(dir: &std::path::Path) -> std::process::Command {
    use std::os::unix::fs::PermissionsExt;
    let fake = dir.join("docker");
    std::fs::write(
        &fake,
        "#!/bin/sh\n\
         [ -t 0 ] || { echo 'not a terminal'; exit 3; }\n\
         echo \"args: $*\"\n\
         printf 'User: '; read user\n\
         stty -echo; printf 'Password: '; read pass; stty echo; echo\n\
         echo \"Hello $user, ${#pass} letters\"\n\
         printf 'Go on? '; read more\n\
         exit $FAKE_END\n",
    )
    .unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::process::Command::new(fake)
}

/// What the person types to the fake: user, password, and yes.
// practices-allow types: the answers typed, in order
const ANSWERS: [&str; 3] = ["jana", "example1", "y"];

/// The fake run once: its events as they came, answering each question
/// from `answers`.
#[cfg(unix)]
// practices-allow types: the answers typed, in order
fn played(end: &str, answers: &[&str]) -> Vec<Event> {
    let dir = tempfile::tempdir().unwrap();
    let mut docker = fake_docker(dir.path());
    docker.env("FAKE_END", end);
    let (events, heard) = async_channel::unbounded();
    let run = Run {
        container: ContainerName("nordbank-vpn".into()),
        command: Command::read("nbvpn connect \"Nordbank Remote\"")
            .unwrap()
            .unwrap(),
        events,
    };
    let (replies, incoming) = async_channel::unbounded();
    let thread = std::thread::spawn(move || {
        if let Err(why) = run.run(docker, &incoming) {
            let _ = run.events.send_blocking(Event::Failed(why));
        }
    });
    let mut answers = answers.iter();
    let mut seen = Vec::new();
    while let Ok(event) = heard.recv_blocking() {
        if let Event::Prompt(_) = &event
            && let Some(a) = answers.next()
        {
            replies
                .send_blocking(Reply::Answer {
                    text: (*a).to_owned(),
                    remember: false,
                    keep_certificate: false,
                })
                .unwrap();
        }
        seen.push(event);
    }
    thread.join().unwrap();
    seen
}

#[cfg(unix)]
#[test]
fn the_command_runs_on_a_terminal_and_takes_the_answers_typed() {
    let seen = played("0", &ANSWERS);
    let mut prompts = seen.iter().filter_map(|e| match e {
        Event::Prompt(p) => Some(p),
        _ => None,
    });
    let (user, password, more) = (
        prompts.next().unwrap(),
        prompts.next().unwrap(),
        prompts.next().unwrap(),
    );
    assert!(matches!(seen.first(), Some(Event::Reached)), "{seen:?}");
    assert!(matches!(seen.last(), Some(Event::Ran)), "{seen:?}");
    let first = words(&user.ask);
    assert!(!secret_asked(&user.ask), "the user isn't a secret");
    // Its words as given, one argument with its space.
    assert!(
        // practices-allow types: what the fake client printed first
        first.starts_with("args: exec -i -t nordbank-vpn nbvpn connect Nordbank Remote\n"),
        "{first}"
    );
    assert!(secret_asked(&password.ask), "the password in dots");
    // Since the answer, the question; the answered line, before it.
    assert_eq!(words(&password.ask), "Password: ");
    let earlier = before(&password.ask);
    assert!(earlier.ends_with("\nUser: jana"), "{earlier}");
    // After the password: the terminal shows its line empty.
    assert_eq!(words(&more.ask), "Hello jana, 8 letters\nGo on? ");
    let earlier = before(&more.ask);
    assert!(
        earlier.ends_with("\nUser: jana\nPassword: "),
        "a password not echoed: {earlier}"
    );
}

/// What the client said before the last answer, as the question carries it.
fn before(ask: &Ask) -> &str {
    match ask {
        Ask::Client { words, .. } => &words.before,
        other => panic!("not the client's words: {other:?}"),
    }
}

#[cfg(unix)]
#[test]
fn a_command_that_fails_says_so_in_the_client_s_last_words() {
    let seen = played("1", &ANSWERS);
    match seen.last() {
        Some(Event::ClientEnded { container, said }) => {
            assert_eq!(container.0, "nordbank-vpn");
            assert_eq!(said, "Go on? y");
        }
        other => panic!("{other:?}"),
    }
}

/// A fake docker whose client holds the VPN until it's interrupted, as
/// openconnect does: Ctrl-C from its terminal (raw here, as docker puts
/// it; the container's own terminal turns it into an interrupt) and it
/// logs off, which `$FAKE_SAID` records, and ends.
#[cfg(unix)]
fn holding_docker(dir: &std::path::Path) -> std::process::Command {
    use std::os::unix::fs::PermissionsExt;
    let fake = dir.join("docker");
    std::fs::write(
        &fake,
        "#!/bin/sh\n\
         stty raw -echo\n\
         echo 'Connected, holding the VPN'\n\
         c=$(dd bs=1 count=1 2>/dev/null | od -An -tx1 | tr -d ' ')\n\
         [ \"$c\" = 03 ] && echo 'logged off' > \"$FAKE_SAID\"\n\
         exit 0\n",
    )
    .unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::process::Command::new(fake)
}

/// Switched off (or Don't connect): the client in its container is
/// interrupted, as Ctrl-C in its terminal would; until 2026-12-05 only
/// docker's end here was killed, which Docker doesn't pass on, so the
/// client went on holding the VPN in its container.
#[cfg(unix)]
#[test]
fn ended_from_crake_the_client_is_interrupted_in_its_container() {
    let dir = tempfile::tempdir().unwrap();
    let said = dir.path().join("said");
    let mut docker = holding_docker(dir.path());
    docker.env("FAKE_SAID", &said);
    let (events, heard) = async_channel::unbounded();
    let replies = Run {
        container: ContainerName("nordbank-vpn".into()),
        command: Command::read("nbvpn connect").unwrap().unwrap(),
        events,
    }
    .start(docker);
    while let Ok(event) = heard.recv_blocking() {
        if let Event::Prompt(_) = event {
            break;
        }
    }
    replies.send_blocking(Reply::Cancel).unwrap();
    let last = std::iter::from_fn(|| heard.recv_blocking().ok()).last();
    let cancelled = format!("{:?}", Some(Event::Failed("Cancelled.".into())));
    assert_eq!(format!("{last:?}"), cancelled);
    let logged_off = std::fs::read_to_string(&said).unwrap_or_default();
    assert_eq!(logged_off, "logged off\n", "the client wasn't interrupted");
}
