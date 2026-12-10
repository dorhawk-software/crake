//! The sign-in window for a container's client Crake doesn't know
//! (another-machine-sign-in.html, "raw"), against a fake docker: its words
//! shown as its terminal shows them, one answer at a time, dots for a
//! password, and the window going once the tunnel is up.

use super::*;

/// A client that greets, asks a user and a password (not echoed), says
/// what it got and ends well; "nope" as the password, it fails.
// practices-allow types: a fake client's script, one per test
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
pub(super) fn nordbank_spec() -> Spec {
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
        }) => words.since.clone(),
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
        |s| matches!(s, Stage::Asking(p) if !crate::signin_view::client::secret(&p.ask)),
    );
    assert_eq!(words(&w.view, cx), "Nordbank remote access\nUser: ");
    w.type_answer("jana", cx);
    w.click("continue", cx);

    w.until(
        "the password asked",
        cx,
        |s| matches!(s, Stage::Asking(p) if crate::signin_view::client::secret(&p.ask)),
    );
    // What it said since the answer, the question; before it, folded
    // (design/proposals/client-words.html, B).
    assert_eq!(words(&w.view, cx), "Password: ");
    let folded = w.view.read_with(cx, |s, _| match &s.stage {
        Stage::Asking(Prompt {
            ask: Ask::Client { words, .. },
            ..
        }) => (words.before.clone(), words.fold_label(s.earlier)),
        other => panic!("not asking: {other:?}"),
    });
    assert_eq!(folded.0, "Nordbank remote access\nUser: jana");
    assert_eq!(folded.1, "Show the 2 lines before your last answer");
    w.click("earlier", cx);
    assert!(w.view.read_with(cx, |s, _| s.earlier), "shown once pressed");
    w.click("earlier", cx);
    assert!(!w.view.read_with(cx, |s, _| s.earlier), "hidden again");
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
        |s| matches!(s, Stage::Asking(p) if crate::signin_view::client::secret(&p.ask)),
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

/// Switched off while its client asks (the panel's switch, or a sign-in
/// opened anew, which ends the one before): the window goes with the
/// command. Until 2026-12-05 the relay ended without a word, and the
/// window waited on a client that was gone.
#[gpui_kit::test]
fn a_sign_in_ended_from_elsewhere_closes_its_window(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let w = open_client(cx, dir.path());
    w.until("the user asked", cx, |s| matches!(s, Stage::Asking(_)));
    cx.update(|cx| {
        cx.default_global::<crate::link::relay::Relays>()
            .end(&nordbank_spec().tunnel);
    });
    let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !w.closed.get() {
        assert!(
            std::time::Instant::now() < end,
            "the window still waits on a client whose sign-in ended"
        );
        cx.run_until_parked();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// A client like openconnect: signed in, it holds the VPN in the
/// foreground and never ends; its last words aren't a question. Its
/// interrupt (the relay's Ctrl-C) leaves a mark in `dir`. It holds only
/// while the test that started it runs: until 2026-12-09 it never ended,
/// and 61 of them were left running on the user's Mac.
fn holds_the_vpn(dir: &Path) -> String {
    format!(
        r#"#!/bin/sh
[ "$1" = exec ] || exit 1
trap 'touch {}/interrupted; exit 130' INT
printf 'Username:'; read user
stty -echo; printf 'Password:'; read pass; stty echo; echo
echo "Configured as 10.50.255.50, with SSL connected and DTLS disabled"
printf 'Failed to open /dev/vhost-net: No such file or directory\n'
while kill -0 $PPID 2>/dev/null; do sleep 1; done
"#,
        dir.display()
    )
}

/// The tunnel up while its client goes on holding the VPN: the window
/// says so and goes; the client goes on. Until 2026-12-06 the window went
/// only once the command ended, which openconnect never does: on the
/// user's Mac it kept asking "Your answer" over the VPN's own words.
#[gpui_kit::test]
fn a_client_that_holds_the_vpn_closes_the_window_once_the_tunnel_is_up(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let docker = fake_with(dir.path(), &holds_the_vpn(dir.path()));
    cx.update(|cx| cx.set_global(crate::link::relay::FakeDocker(docker)));
    let w = open_spec(cx, nordbank_spec());
    w.until("the user asked", cx, |s| matches!(s, Stage::Asking(_)));
    w.type_answer("alice", cx);
    w.click("continue", cx);
    w.until(
        "the password asked",
        cx,
        |s| matches!(s, Stage::Asking(p) if crate::signin_view::client::secret(&p.ask)),
    );
    w.type_answer("hunter2", cx);
    w.click("continue", cx);
    w.model.update(cx, |m, cx| {
        // practices-allow types: the tunnel's name as craked's API carries it
        let acme = m.tunnels.iter_mut().find(|t| t.name == "acme");
        acme.expect("the demo's ACME").state = crake_proto::TunnelState::Connected.as_str().into();
        cx.notify();
    });
    w.until("up", cx, |s| *s == Stage::Up);
    // "Connected" is shown a moment, then the window goes.
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    assert!(w.closed.get(), "connected, yet the window stays");
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        !dir.path().join("interrupted").exists(),
        "the window's going ended the client that holds the VPN"
    );
    cx.update(|cx| {
        cx.default_global::<crate::link::relay::Relays>()
            .end(&nordbank_spec().tunnel);
    });
}

/// A client that signs in through a browser: it opens its page (as
/// Crake's stand-in for xdg-open writes it) and waits for the answer.
// practices-allow types: a fake client's script, one per test
const OPENS_A_PAGE: &str = r#"#!/bin/sh
[ "$1" = exec ] || exit 1
echo "Nordbank single sign-on"
printf '\033]7301;page;https://login.nordbank.example/sso?s=1\007'
printf '\033]7301;page;https://elsewhere.example/\007'
echo "Waiting for the browser"
sleep 30
"#;

/// A host a page was on.
fn host(name: &str) -> crate::prefs::PageHost {
    crate::prefs::PageHost(name.to_owned())
}

/// Crake's settings, kept nowhere, with the hosts tunnel acme's pages
/// were opened on.
fn opened_before(cx: &mut TestAppContext, hosts: crate::prefs::PageHosts) {
    let mut prefs = crate::prefs::Prefs {
        scratch: true,
        ..Default::default()
    };
    prefs
        .pages
        .insert(crate::prefs::TunnelName("acme".into()), hosts);
    cx.update(|cx| cx.set_global(prefs));
}

/// The window opened on the client that opens a page.
fn open_page_client(cx: &mut TestAppContext, dir: &Path, hosts: crate::prefs::PageHosts) -> Opened {
    let docker = fake_with(dir, OPENS_A_PAGE);
    cx.update(|cx| cx.set_global(crate::link::relay::FakeDocker(docker)));
    opened_before(cx, hosts);
    open_spec(cx, nordbank_spec())
}

/// The question for the fake client's page.
fn asks_to_open(moved_from: Option<crate::prefs::PageHost>) -> Ask {
    Ask::OpenPage(crate::signin::PageAsked {
        page: crake_proto::link::page::Page::read("https://login.nordbank.example/sso?s=1")
            .unwrap(),
        container: crate::link::ContainerName("nordbank-vpn".into()),
        moved_from,
    })
}

/// What the window asks now, if it's a page.
fn asked(view: &Entity<SignIn>, cx: &mut TestAppContext) -> Option<Ask> {
    view.read_with(cx, |s, _| match &s.stage {
        Stage::Asking(p) if matches!(p.ask, Ask::OpenPage(_)) => Some(p.ask.clone()),
        _ => None,
    })
}

#[gpui_kit::test]
fn a_client_s_page_on_a_new_host_is_asked_about_then_opened_once(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let w = open_page_client(cx, dir.path(), crate::prefs::PageHosts::default());
    w.until("the question", cx, |s| matches!(s, Stage::Asking(_)));
    assert_eq!(asked(&w.view, cx), Some(asks_to_open(None)));
    w.click("open-page", cx);
    w.until(
        "the page",
        cx,
        // practices-allow types: the address the fake client opened
        |s| matches!(s, Stage::Browser { url, .. } if url == "https://login.nordbank.example/sso?s=1"),
    );
    cx.update(|cx| {
        let pages = &cx.global::<crate::prefs::Prefs>().pages;
        let acme = &pages[&crate::prefs::TunnelName("acme".into())];
        assert!(acme.has(&host("login.nordbank.example")));
    });
    // The second page isn't opened or asked about: one in a sign-in.
    // Nothing else asks either: the client's words while it waits aren't
    // a question (the relay's quiet is real time).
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

#[gpui_kit::test]
fn a_page_on_a_host_opened_before_opens_at_once(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let opened = crate::prefs::PageHosts(vec![host("login.nordbank.example")]);
    let w = open_page_client(cx, dir.path(), opened);
    w.until("the page", cx, |s| matches!(s, Stage::Browser { .. }));
    w.click("cancel", cx);
}

#[gpui_kit::test]
fn a_page_on_another_domain_says_where_it_was_before(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    // Opened before on a host of another domain: the question says it moved.
    let opened = crate::prefs::PageHosts(vec![host("sso.globex.example")]);
    let w = open_page_client(cx, dir.path(), opened);
    w.until("the question", cx, |s| matches!(s, Stage::Asking(_)));
    assert_eq!(
        asked(&w.view, cx),
        Some(asks_to_open(Some(host("sso.globex.example"))))
    );
    // Don't connect: the window goes, the tunnel is switched off.
    w.click("no", cx);
    assert!(w.closed.get());
    // Another host of a domain opened before is asked about as new.
    let opened = crate::prefs::PageHosts(vec![host("sso.nordbank.example")]);
    let w = open_page_client(cx, dir.path(), opened);
    w.until("the question", cx, |s| matches!(s, Stage::Asking(_)));
    assert_eq!(asked(&w.view, cx), Some(asks_to_open(None)));
    w.click("no", cx);
}

/// A client that says more than the box holds before its first question,
/// then a short second one.
// practices-allow types: a fake client's script, one per test
const TALKATIVE: &str = r#"#!/bin/sh
[ "$1" = exec ] || exit 1
for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do echo "line $i"; done
printf 'User: '; read user
stty -echo; printf 'Password: '; read pass; stty echo; echo
sleep 600
"#;

/// Is the fade over the box's top (lines scrolled away above) painted?
fn faded(w: &Opened, cx: &mut TestAppContext) -> bool {
    cx.update_window(w.window, |_, window, cx| window.render_frame(cx))
        .unwrap();
    w.view.read_with(cx, |s, _| s.faded.get())
}

/// The box keeps to its end, and fades at its top only while lines are
/// scrolled away above (design/proposals/client-words.html, B). Seen
/// 2026-12-06 beside the proposal: the password's three lines still
/// faded, as the certificate's long box had been.
#[gpui_kit::test]
fn the_box_fades_at_its_top_only_while_lines_are_scrolled_away(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let docker = fake_with(dir.path(), TALKATIVE);
    cx.update(|cx| cx.set_global(crate::link::relay::FakeDocker(docker)));
    let w = open_spec(cx, nordbank_spec());
    w.until("the user asked", cx, |s| matches!(s, Stage::Asking(_)));
    faded(&w, cx);
    cx.run_until_parked();
    assert!(faded(&w, cx), "21 lines in a box of 12: the top fades");

    w.type_answer("jana", cx);
    w.click("continue", cx);
    w.until(
        "the password asked",
        cx,
        |s| matches!(s, Stage::Asking(p) if crate::signin_view::client::secret(&p.ask)),
    );
    faded(&w, cx);
    cx.run_until_parked();
    assert!(!faded(&w, cx), "one line, nothing scrolled away");

    // The lines before, shown: the box is full again, kept at its end.
    w.click("earlier", cx);
    faded(&w, cx);
    cx.run_until_parked();
    assert!(faded(&w, cx), "the earlier lines scroll away above");
    w.click("cancel", cx);
}
