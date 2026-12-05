//! The sign-in window for a container's client Crake doesn't know
//! (another-machine-sign-in.html, "raw"), against a fake docker: its words
//! shown as its terminal shows them, one answer at a time, dots for a
//! password, and the window going once the tunnel is up.

use super::*;

/// A client that greets, asks a user and a password (not echoed), says
/// what it got and ends well; "nope" as the password, it fails.
const CLIENT: &str = r#"#!/bin/sh
# Only the sign-in command is played: docker info, cp or inspect fail.
[ "$1" = exec ] || exit 1
echo "Nordbank remote access"
printf 'User: '; read user
stty -echo; printf 'Password: '; read pass; stty echo; echo
[ "$pass" = nope ] && { echo "Login failed."; exit 1; }
echo "Connected as $user"
"#;

fn open_client(cx: &mut TestAppContext, dir: &Path) -> Opened {
    let docker = fake_with(dir, CLIENT);
    cx.update(|cx| cx.set_global(crate::link::relay::FakeDocker(docker)));
    open_spec(cx, nordbank_spec())
}

/// Nordbank, its client in the container nordbank-vpn.
fn nordbank_spec() -> Spec {
    {
        Spec {
            tunnel: "acme".into(),
            display: "Nordbank".into(),
            gateway: "container:nordbank-vpn".into(),
            protocol: "link".into(),
            user: String::new(),
            auth_args: vec![],
            extra_args: vec![],
            user_agent: None,
            keyring: false,
            certificate_kept: false,
            openconnect: None,
            trusted: None,
            command: Some("nbvpn connect".into()),
        }
    }
}

/// What the client said, as the window shows it now.
fn words(view: &Entity<SignIn>, cx: &mut TestAppContext) -> String {
    view.read_with(cx, |s, _| match &s.stage {
        Stage::Asking(Prompt {
            ask: Ask::Client { words, .. },
            ..
        }) => words.clone(),
        other => panic!("not asking: {other:?}"),
    })
}

#[gpui_kit::test]
fn a_container_s_client_is_answered_in_its_own_words(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let w = open_client(cx, dir.path());
    w.until(
        "the user asked",
        cx,
        |s| matches!(s, Stage::Asking(p) if matches!(p.ask, Ask::Client { secret: false, .. })),
    );
    assert_eq!(words(&w.view, cx), "Nordbank remote access\nUser: ");
    w.type_answer("jana", cx);
    w.click("continue", cx);

    w.until(
        "the password asked",
        cx,
        |s| matches!(s, Stage::Asking(p) if matches!(p.ask, Ask::Client { secret: true, .. })),
    );
    assert_eq!(
        words(&w.view, cx),
        "Nordbank remote access\nUser: jana\nPassword: "
    );
    // A password in dots, which Show shows.
    w.click("show", cx);
    w.type_answer("example1", cx);
    w.click("continue", cx);

    // The command ran well: waiting for the VPN, then up, and gone.
    w.until("waiting for the VPN", cx, |s| *s == Stage::Connecting);
    w.model.update(cx, |m, cx| {
        // practices-allow types: the tunnel's name as craked's API carries it
        let acme = m.tunnels.iter_mut().find(|t| t.name == "acme");
        acme.expect("the demo's ACME").state = "connected".into();
        cx.notify();
    });
    w.until("up", cx, |s| *s == Stage::Up);
}

#[gpui_kit::test]
fn a_client_that_turns_the_answer_down_says_so_and_don_t_connect_ends_it(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let w = open_client(cx, dir.path());
    w.until("the user asked", cx, |s| matches!(s, Stage::Asking(_)));
    w.type_answer("jana", cx);
    w.click("continue", cx);
    w.until(
        "the password asked",
        cx,
        |s| matches!(s, Stage::Asking(p) if matches!(p.ask, Ask::Client { secret: true, .. })),
    );
    w.type_answer("nope", cx);
    w.click("continue", cx);
    w.until("the failure", cx, |s| matches!(s, Stage::Failed { .. }));
    let reason = w.view.read_with(cx, |s, _| {
        let Stage::Failed { reason, .. } = &s.stage else {
            unreachable!("waited for the failure")
        };
        reason.clone()
    });
    // The helpdesk's copy says how it ended; the card, the client's words.
    assert_eq!(
        reason,
        "The command in nordbank-vpn ended. The client said: \u{201c}Login failed.\u{201d}"
    );
    let card = w.view.read_with(cx, |s, _| {
        let Stage::Failed { reason, at } = &s.stage else {
            unreachable!("waited for the failure")
        };
        crate::signin_view::client::failure(&s.spec, reason, *at, s.client_said.as_deref())
    });
    let card = card.expect("the client's card, not the gateway's");
    assert_eq!(card.title, "Couldn\u{2019}t connect Nordbank");
    assert_eq!(
        card.said_line.as_deref(),
        Some("The client said: \u{201c}Login failed.\u{201d}")
    );

    // Tried again, then Don't connect: the tunnel's helper goes too.
    let w = open_client(cx, dir.path());
    w.until("the user asked", cx, |s| matches!(s, Stage::Asking(_)));
    w.click("cancel", cx);
    assert!(w.closed.get());
    let request = w.requests.try_recv();
    assert!(
        // practices-allow types: the tunnel's name as craked's API carries it
        matches!(&request, Ok(Request::Switch(t, false)) if t == "acme"),
        "Don't connect switches the tunnel off: {request:?}"
    );
}

/// A client that signs in through a browser: it opens its page (as
/// Crake's stand-in for xdg-open writes it) and waits for the answer.
const OPENS_A_PAGE: &str = r#"#!/bin/sh
[ "$1" = exec ] || exit 1
echo "Nordbank single sign-on"
printf '\033]7301;page;https://login.nordbank.example/sso?s=1\007'
printf '\033]7301;page;https://elsewhere.example/\007'
echo "Waiting for the browser"
sleep 30
"#;

#[gpui_kit::test]
fn a_client_s_page_opens_in_the_browser_once(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let docker = fake_with(dir.path(), OPENS_A_PAGE);
    cx.update(|cx| cx.set_global(crate::link::relay::FakeDocker(docker)));
    let w = open_spec(cx, nordbank_spec());
    w.until(
        "the page",
        cx,
        // practices-allow types: the address the fake client opened
        |s| matches!(s, Stage::Browser { url, .. } if url == "https://login.nordbank.example/sso?s=1"),
    );
    // The second page isn't opened: one in a sign-in. Nothing asks
    // either: the client's words while it waits aren't a question (the
    // relay's quiet is real time).
    std::thread::sleep(crate::link::relay::QUIET * 3);
    cx.run_until_parked();
    w.view.read_with(cx, |s, _| {
        assert!(
            matches!(&s.stage, Stage::Browser { url, .. } if url.contains("nordbank")),
            "{:?}",
            s.stage
        );
    });
    w.click("cancel", cx);
    assert!(w.closed.get());
}
