//! New tunnel with another machine (another-machine.html, A, C and E): a
//! container chosen from what Docker knows (tests see `machine::sample`,
//! never this computer's Docker), the check's notice, no Everything.

use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, AppContext, ScrollDelta, TestAppContext, point, px};

use super::tests::open;

/// The step scrolled to its end, where Another machine and the
/// containers are.
fn to_the_end(window: AnyWindowHandle, cx: &mut TestAppContext) {
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.scroll("body", ScrollDelta::Pixels(point(px(0.), px(-4000.))), cx);
    })
    .unwrap();
    cx.run_until_parked();
}

#[gpui_kit::test]
fn a_container_s_vpn_client_is_a_tunnel(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let w = open(cx);
    w.type_into(|t| t.name.clone(), "ACME", cx);
    // Last in the list, under its own heading.
    to_the_end(w.window, cx);
    w.click("protocol-link", cx);
    assert_eq!(w.read(cx, |t| t.protocol), "link");
    assert!(w.shown("protocols-more", cx), "the rest of the list folded");

    // Those that can hold a VPN, running or not; the rest when asked.
    assert!(w.shown("machine-acme-vpn", cx));
    assert!(w.shown("machine-nordbank-vpn", cx));
    assert!(!w.shown("machine-postgres", cx));
    to_the_end(w.window, cx);
    w.click("machines-all", cx);
    assert!(w.shown("machine-postgres", cx));
    to_the_end(w.window, cx);
    w.click("machines-all", cx);
    assert!(!w.shown("machine-postgres", cx));

    // None chosen: said where Continue was pressed.
    w.click("next", cx);
    assert_eq!(w.read(cx, |t| t.step), 1);
    assert_eq!(
        w.read(cx, |t| t.problem.clone()).as_deref(),
        Some("Which container? Choose the one its VPN client runs in.")
    );
    to_the_end(w.window, cx);
    w.click("machine-acme-vpn", cx);
    w.click("next", cx);

    // Step 2: signed in there; the check's notice, and Continue at once.
    assert_eq!(w.read(cx, |t| t.step), 2);
    assert!(w.shown("machine-check", cx));
    assert!(!w.shown(("method", 0usize), cx), "no sign-in methods");
    w.click("next", cx);

    // Step 3: three modes, no Everything.
    assert_eq!(w.read(cx, |t| t.step), 3);
    assert!(w.shown(("mode", 2usize), cx));
    assert!(!w.shown(("mode", 3usize), cx), "no Everything");
    w.click("next", cx);

    let fields = w.added();
    // practices-allow types: the fields, as craked's API carries them
    assert_eq!(fields["display_name"], "ACME");
    // practices-allow types: the fields, as craked's API carries them
    assert_eq!(fields["protocol"], "link");
    // practices-allow types: the fields, as craked's API carries them
    assert_eq!(fields["gateway"], "container:acme-vpn");
    // practices-allow types: the fields, as craked's API carries them
    assert_eq!(fields["mode"], "learn");
}

#[gpui_kit::test]
fn everything_chosen_before_is_learning_for_another_machine(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let w = open(cx);
    w.view.update(cx, |t, _| t.mode = "full");
    to_the_end(w.window, cx);
    w.click("protocol-link", cx);
    assert_eq!(w.read(cx, |t| t.mode), "learn");
}
