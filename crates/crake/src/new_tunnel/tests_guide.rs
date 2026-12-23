//! D2's gateway, suggested name and searchable protocol preview.
use super::tests::{open, open_as_the_app};
use super::*;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

#[gpui_kit::test]
fn gateway_then_name_and_group_share_the_available_width(cx: &mut TestAppContext) {
    let w = open(cx);
    cx.simulate_window_resize(w.window, gpui_kit::size(px(WIDTH), px(1000.)));
    w.type_into(|t| t.gateway.clone(), "gw.nordbank.example", cx);
    w.view.update(cx, |t, cx| {
        t.detecting = None;
        t.detect = Detect::Done(Found::AnyConnect {
            groups: vec!["Employees".into(), "Contractors".into()],
            expires: None,
        });
        t.group = Some("Employees".into());
        cx.notify();
    });
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        let group = window.find("group").bounds();
        let next = window.find("next").bounds();
        let edge = crate::chrome::CARD_BORDERS / 2.;
        assert_eq!(group.origin.x, px(367.));
        assert_eq!(group.size.width, px(329. - edge));
        assert_eq!(group.origin.y, px(320. + edge));
        assert_eq!(next.origin.y, px(422. + edge));
    })
    .unwrap();
    w.click("group", cx);
    w.click(("group", 1usize), cx);
    assert_eq!(
        w.read(cx, |t| t.group.clone()).as_deref(),
        Some("Contractors")
    );
}

#[gpui_kit::test]
fn openvpn_without_profiles_offers_both_import_sources(cx: &mut TestAppContext) {
    let w = open(cx);
    w.view.update(cx, |t, _| t.profiles.clear());
    w.choose(super::tests::OPENVPN, cx);
    assert!(w.shown("import-file", cx));
    assert!(w.shown("import-address", cx));
    w.click("import-address", cx);
    assert!(w.read(cx, |t| t.from_address.shown));
}

#[gpui_kit::test]
fn confirming_the_current_protocol_keeps_a_saved_group(cx: &mut TestAppContext) {
    let w = open(cx);
    w.choose(1, cx);
    w.view
        .update(cx, |t, _| t.group = Some("Contractors".into()));
    w.choose(1, cx);
    assert_eq!(
        w.read(cx, |t| t.group.clone()).as_deref(),
        Some("Contractors")
    );
}

#[gpui_kit::test]
fn preview_is_reversible_and_search_accepts_aliases(cx: &mut TestAppContext) {
    let w = open(cx);
    w.click("protocols-more", cx);
    w.type_into(|t| t.query.clone(), "FortiClient", cx);
    assert!(w.shown(("protocol", 5usize), cx));
    assert!(w.shown(("protocol", 9usize), cx));
    w.click(("protocol", 9usize), cx);
    assert_eq!(w.read(cx, |t| t.protocol), "auto");
    w.click("server-back", cx);
    assert_eq!(w.read(cx, |t| t.protocol), "auto");
    w.click("protocols-more", cx);
    w.type_into(|t| t.query.clone(), "nothing matches", cx);
    assert!(!w.shown("use-protocol", cx));
    w.retype(|t| t.query.clone(), "secure PULSE", cx);
    w.click("use-protocol", cx);
    assert_eq!(w.read(cx, |t| t.protocol), "pulse");
    w.type_into(|t| t.gateway.clone(), "https://vpn.acme.example/", cx);
    assert!(w.read(cx, |t| t.detecting.is_none()));
    assert_eq!(
        // practices-allow types: field name from the AddTunnel wire contract
        w.view.update(cx, |t, cx| t.fields(cx))["gateway"],
        "vpn.acme.example"
    );
}

#[gpui_kit::test]
fn keyboard_finds_and_accepts_a_protocol(cx: &mut TestAppContext) {
    let w = open_as_the_app(cx);
    w.click("protocols-more", cx);
    // practices-allow types: GPUI tests take keystrokes as text
    let press = |key: &str, cx: &mut TestAppContext| {
        cx.update_window(w.window, |_, window, cx| {
            window.render_frame(cx);
            window.press(key, cx);
        })
        .unwrap();
        cx.run_until_parked();
    };
    press("down", cx);
    assert_eq!(
        w.read(cx, |t| families::FAMILIES[t.preview_index].wire),
        "openvpn"
    );
    press("escape", cx);
    assert!(!w.read(cx, |t| t.protocols_open));
    w.click("protocols-more", cx);
    w.type_into(|t| t.query.clone(), ".ovpn", cx);
    press("enter", cx);
    assert_eq!(w.read(cx, |t| t.protocol), "openvpn");
}

#[gpui_kit::test]
fn gateway_suggests_a_name_until_the_person_edits_it(cx: &mut TestAppContext) {
    let w = open(cx);
    let shown = |cx: &mut TestAppContext| {
        w.view
            .read_with(cx, |t, cx| t.name.read(cx).value().to_string())
    };
    w.type_into(|t| t.gateway.clone(), "https://gw.nordbank.example/", cx);
    assert_eq!(shown(cx), "Nordbank");
    w.retype(|t| t.gateway.clone(), "remote.globex.example:8443", cx);
    assert_eq!(shown(cx), "Globex");
    w.retype(|t| t.name.clone(), "Office", cx);
    w.retype(|t| t.gateway.clone(), "vpn.acme.example", cx);
    assert_eq!(shown(cx), "Office");
}

#[gpui_kit::test]
fn a_pasted_sign_in_url_never_starts_detection(cx: &mut TestAppContext) {
    let w = open(cx);
    w.type_into(
        |t| t.gateway.clone(),
        "https://user@vpn.acme.example/login",
        cx,
    );
    assert!(w.read(cx, |t| t.detecting.is_none()));
}

/// Once the gateway has answered, the protocols fold behind "Choose the
/// protocol yourself"; opened, they're all there to pick
/// (design/proposals/critique-2026-10-15, 3).
#[gpui_kit::test]
fn the_protocols_fold_once_the_gateway_answered(cx: &mut TestAppContext) {
    let w = open(cx);
    let shows = |id: gpui_kit::ElementId, cx: &mut TestAppContext| {
        cx.update_window(w.window, |_, window, cx| {
            window.render_frame(cx);
            window.try_find(id).is_some()
        })
        .unwrap()
    };
    assert!(!shows(("protocol", 1usize).into(), cx));
    assert!(shows("protocols-more".into(), cx));
    w.view.update(cx, |v, cx| {
        v.detect = Detect::Done(Found::AnyConnect {
            groups: Vec::new(),
            expires: None,
        });
        cx.notify();
    });
    assert!(shows("protocols-more".into(), cx), "folded");
    assert!(!shows(("protocol", 1usize).into(), cx));

    w.click("protocols-more", cx);
    assert!(shows(("protocol", 8usize).into(), cx), "opened");
    w.choose(1usize, cx);
    assert_eq!(w.view.read_with(cx, |v, _| v.protocol), "anyconnect");
}
