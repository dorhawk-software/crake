//! The panel's window follows the height of what it holds.

use super::*;

/// The panel opens at an estimate and grows to what it holds: the
/// first-route notice was left out of view until it did.
#[gpui_kit::test]
fn the_panel_grows_to_the_first_route_notice(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    let estimate = w.model.update(cx, |m, cx| {
        *m = crate::model::demo_moment(m.clone(), "first");
        m.tunnels.truncate(1);
        let first = m.first_route().unwrap().ts.clone();
        m.log.retain(|e| e.ts == first);
        cx.notify();
        Panel::height(m)
    });
    cx.simulate_window_resize(w.window, gpui_kit::size(px(WIDTH), px(estimate)));
    crate::journey_kit::settle(cx, w.window);
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        let got_it = window.find("first-route-got-it");
        assert!(
            got_it.visible(),
            "\"Got it\" at {:?} in a window of {:?}",
            got_it.bounds(),
            window.viewport_size()
        );
    })
    .unwrap();
}

/// Any height the panel wasn't opened with.
const HEIGHT_MEASURED: f32 = 700.;

/// Opening upward, the panel reopens at its measured height: what's clicked
/// next is in the new window (Windows' journey, which opens it upward).
#[gpui_kit::test]
fn a_click_follows_the_panel_that_reopened(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_global(Prefs {
            scratch: true,
            ..Prefs::default()
        });
        crate::start(
            cx,
            crate::Setup {
                model: crate::model::demo(),
                x11: false,
                demo: true,
                connect: None,
                tray: false,
                single_instance: false,
                openvpn3: false,
                autostart: false,
            },
        );
    });
    let before = crate::journey_kit::panel(cx);
    cx.update(|cx| crate::refit_panel(HEIGHT_MEASURED, cx));
    let after = crate::journey_kit::settle(cx, before);
    assert_ne!(before, after, "it reopened");
    crate::journey_kit::click(cx, before, ("decision-time", 0_usize));
    assert!(
        crate::journey_kit::window::<crate::log_view::Log>(cx).is_some(),
        "the click reached the panel that's open"
    );
}
