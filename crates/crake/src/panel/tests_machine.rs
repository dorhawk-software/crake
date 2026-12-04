//! A tunnel through another machine in the panel, headless: what it waits
//! for, said under its row with the machine named
//! (design/proposals/another-machine/prototype.html), and the machine at
//! the end of its profile line otherwise (through-a-machine.html, M).

use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, ElementId, TestAppContext, WindowOptions};

use super::*;
use crate::model::DemoState;
use crate::prefs::Prefs;
use crate::tray::Badge;

/// The panel's window and what it shows.
struct Opened {
    window: AnyWindowHandle,
    model: Entity<Model>,
}

/// The panel over the demo with ACME through acme-vpn, in `state`.
fn open(cx: &mut TestAppContext, state: DemoState) -> Opened {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_global(Prefs {
            scratch: true,
            ..Prefs::default()
        });
    });
    let model = cx.new(|_| state.of(crate::model::demo()));
    let (tx, _requests) = async_channel::unbounded();
    let shown = model.clone();
    let (window, _) = cx.update(|cx| {
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            let motion = Motion::new(shown.read(cx));
            cx.new(|cx| Panel::new(shown, tx, motion, false, window, cx))
        })
        .expect("a window")
    });
    cx.run_until_parked();
    Opened { window, model }
}

/// Whether the panel shows a line with this wording.
// practices-allow types: the line's words, which are its element's id
fn shows(window: AnyWindowHandle, wording: &str, cx: &mut TestAppContext) -> bool {
    let id = ElementId::Name(wording.to_owned().into());
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.try_find(id).is_some()
    })
    .unwrap()
}

/// The ACME row's state, as the model says it.
fn acme_words(model: &Entity<Model>, cx: &mut TestAppContext) -> String {
    model.read_with(cx, |m, _| {
        // practices-allow types: the demo's own tunnel, by its name
        let acme = m.tunnels.iter().find(|t| t.name == "acme").unwrap();
        crate::model::tunnel_state(acme)
    })
}

#[gpui_kit::test]
fn waiting_for_you_says_where_to_sign_in(cx: &mut TestAppContext) {
    let Opened { window, model } = open(cx, DemoState::MachineWaiting);
    assert_eq!(acme_words(&model, cx), "Waiting for you");
    assert!(shows(window, "Sign in inside acme-vpn.", cx));
    // It needs you: amber, and Crake still listens.
    let shape = model.read_with(cx, |m, _| m.shape());
    assert_eq!(shape.badged().1, Some(Badge::Warning));
    assert_eq!(model.read_with(cx, |m, _| m.status()), "Listening");
}

#[gpui_kit::test]
fn a_vpn_down_inside_says_what_waits_for_it(cx: &mut TestAppContext) {
    let Opened { window, model } = open(cx, DemoState::MachineDown);
    assert_eq!(acme_words(&model, cx), "Its VPN is down");
    assert!(shows(
        window,
        "If acme-vpn asks, sign in there. What goes through it can\u{2019}t be reached until it\u{2019}s back.",
        cx
    ));
    assert_eq!(model.read_with(cx, |m, _| m.status()), "Listening");
}

#[gpui_kit::test]
fn connected_it_has_no_line_under_it(cx: &mut TestAppContext) {
    let Opened { window, model } = open(cx, DemoState::Machine);
    assert_eq!(acme_words(&model, cx), "Connected \u{b7} 5 hosts");
    assert!(!shows(window, "Sign in inside acme-vpn.", cx));
}
