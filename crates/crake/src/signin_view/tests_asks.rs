//! A container client's question Crake recognises, asked in its own
//! words (design/proposals/client-asks.html, A), against a fake docker:
//! the certificate's Trust it this time and Show the certificate, the
//! field named for what it asks, a yes-or-no question's two answers and
//! where the keyboard starts, and the answer typed yourself.

use super::client::nordbank_spec;
use super::*;
use crate::link::asked::Asked;

/// A client that asks openconnect's certificate question until it's
/// answered yes (anything but yes or no shows the certificate), then a
/// username and a password.
const CERTIFICATE: &str = r#"#!/bin/sh
[ "$1" = exec ] || exit 1
echo "Server certificate verify failed: signer not found"
while :; do
  printf "Enter 'yes' to accept, 'no' to abort; anything else to view: "; read a
  case "$a" in
    yes) break ;;
    no) exit 1 ;;
    *) echo "Subject: CN=gw.nordbank.example" ;;
  esac
done
printf 'Username: '; read user
stty -echo; printf 'Password: '; read pass; stty echo; echo
echo "Connected as $user"
"#;

/// A client that asks two yes-or-no questions, the first with a default,
/// saying what it was told; a yes to the second connects.
const YES_NO: &str = r#"#!/bin/sh
[ "$1" = exec ] || exit 1
echo "Another session is open for jana."
printf 'End it and continue? [y/N] '; read a
echo "said $a"
printf 'Go on? (yes/no) '; read b
[ "$b" = yes ] || exit 1
echo "Connected"
"#;

// practices-allow types: a fake client's script, one per test
fn open_with(script: &str, cx: &mut TestAppContext, dir: &Path) -> Opened {
    let docker = fake_with(dir, script);
    cx.update(|cx| cx.set_global(crate::link::relay::FakeDocker(docker)));
    open_spec(cx, nordbank_spec())
}

/// What the client asks now, as Crake recognised it.
fn asked(view: &Entity<SignIn>, cx: &mut TestAppContext) -> Asked {
    view.read_with(cx, |s, _| match &s.stage {
        Stage::Asking(Prompt {
            ask: Ask::Client { asked, .. },
            ..
        }) => asked.clone(),
        other => panic!("not asking: {other:?}"),
    })
}

/// The field's label now.
fn label(view: &Entity<SignIn>, cx: &mut TestAppContext) -> String {
    view.read_with(cx, |s, _| match &s.stage {
        Stage::Asking(prompt) => prompt.label.clone(),
        other => panic!("not asking: {other:?}"),
    })
}

/// What the client said since the last answer.
fn since(view: &Entity<SignIn>, cx: &mut TestAppContext) -> String {
    view.read_with(cx, |s, _| match &s.stage {
        Stage::Asking(Prompt {
            ask: Ask::Client { words, .. },
            ..
        }) => words.since.clone(),
        other => panic!("not asking: {other:?}"),
    })
}

/// Whether the window shows the control `id`.
fn shows(window: AnyWindowHandle, id: impl Into<ElementId>, cx: &mut TestAppContext) -> bool {
    let id = id.into();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.try_find(id).is_some()
    })
    .unwrap()
}

/// Whether `handle` has the keyboard.
fn has_keys(
    w: &Opened,
    handle: impl Fn(&SignIn) -> &gpui_kit::FocusHandle,
    cx: &mut TestAppContext,
) -> bool {
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        handle(w.view.read(cx)).is_focused(window)
    })
    .unwrap()
}

fn asks_certificate(s: &Stage) -> bool {
    matches!(
        s,
        Stage::Asking(Prompt {
            ask: Ask::Client {
                asked: Asked::Certificate,
                ..
            },
            ..
        })
    )
}

#[gpui_kit::test]
fn openconnect_s_certificate_is_trusted_this_time_in_crake_s_words(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let w = open_with(CERTIFICATE, cx, dir.path());
    w.until("the certificate asked", cx, asks_certificate);
    // A look first, as at Crake's own trust card; no field to type in.
    assert!(
        has_keys(&w, |s| &s.dont_connect, cx),
        "starts on Don't connect"
    );
    assert!(
        !shows(w.window, "continue", cx),
        "answered with its buttons"
    );
    assert!(
        !w.view.read_with(cx, |s, _| s.question_in_the_box()),
        "openconnect's question leaves the box for Crake's"
    );

    // Show the certificate: openconnect prints it, and asks again.
    w.click("show-certificate", cx);
    w.until("the certificate shown", cx, |s| {
        asks_certificate(s)
            && matches!(s, Stage::Asking(Prompt { ask: Ask::Client { words, .. }, .. })
                if words.since.contains("CN=gw.nordbank.example"))
    });

    w.click("yes", cx);
    w.until("the username asked", cx, |s| {
        matches!(
            s,
            Stage::Asking(Prompt {
                ask: Ask::Client {
                    asked: Asked::Username,
                    ..
                },
                ..
            })
        )
    });
    // Named for what it asks; a field's question has no buttons.
    assert_eq!(label(&w.view, cx), "Username");
    assert!(!shows(w.window, "type-it", cx));
    w.type_answer("jana", cx);
    w.click("continue", cx);
    w.until(
        "the password asked",
        cx,
        |s| matches!(s, Stage::Asking(p) if crate::signin_view::client::secret(&p.ask)),
    );
    assert_eq!(label(&w.view, cx), "Password");
    w.type_answer("example1", cx);
    w.click("continue", cx);
    w.until("waiting for the VPN", cx, |s| *s == Stage::Connecting);
}

#[gpui_kit::test]
fn a_yes_or_no_question_is_answered_with_a_button_or_typed(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let w = open_with(YES_NO, cx, dir.path());
    w.until("the first question", cx, |s| matches!(s, Stage::Asking(_)));
    let Asked::YesNo(first) = asked(&w.view, cx) else {
        panic!("a yes-or-no question");
    };
    assert_eq!(first.question, "End it and continue?");
    assert_eq!(label(&w.view, cx), crate::link::relay::ANSWER);
    // [y/N]: the keyboard starts on the client's default, Answer no.
    assert!(
        has_keys(&w, |s| &s.default_answer, cx),
        "starts on the default"
    );

    // Answer no sends the form's "n".
    w.click(("choice", 1usize), cx);
    w.until("the second question", cx, |s| {
        matches!(s, Stage::Asking(Prompt { ask: Ask::Client { words, .. }, .. })
            // practices-allow types: the client's words, as it said them
            if words.since.starts_with("said n\n"))
    });
    // (yes/no) has no default: neither answer has the keyboard.
    assert!(has_keys(&w, |s| &s.focus, cx), "starts on neither");

    // Typed yourself: the question as the client wrote it, over the field.
    w.click("type-it", cx);
    assert!(shows(w.window, "continue", cx) && !shows(w.window, ("choice", 0usize), cx));
    assert!(w.view.read_with(cx, |s, _| s.question_in_the_box()));
    assert_eq!(since(&w.view, cx), "said n\nGo on? (yes/no) ");
    w.click("with-buttons", cx);
    assert!(
        shows(w.window, ("choice", 0usize), cx),
        "back to the buttons"
    );
    w.click("type-it", cx);
    w.type_answer("yes", cx);
    w.click("continue", cx);
    w.until("waiting for the VPN", cx, |s| *s == Stage::Connecting);
}
