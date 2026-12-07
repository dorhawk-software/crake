//! A .ovpn profile from an address (ovpn-from-address.html, B), in a
//! headless window: the list under Import .ovpn…, the address where
//! Gateway was, and what each answer does. The fetch is `ovpn_fetch`'s
//! fake: each test gives its own address's answer, and nothing reaches
//! the network.

use gpui_kit::TestAppContext;

use super::tests::{Opened, open, open_editing};
use super::*;
use crate::ovpn_fetch::{self, Got, Host, NotTaken};

const PROFILE: &str = "client\nremote gw.initech.example 1194\n<ca>\nx\n</ca>\n";

/// Import .ovpn… → An address…, `address` typed, Import pressed.
// practices-allow types: the address as a person types it
fn import_from(w: &Opened, address: &str, cx: &mut TestAppContext) {
    w.click("import-ovpn", cx);
    assert!(w.shown("import-file", cx), "A file on this computer…");
    w.click("import-address", cx);
    assert!(
        !w.shown("import-ovpn", cx),
        "Import .ovpn… leaves the heading"
    );
    w.type_into(|t| t.from_address.field.clone(), address, cx);
    w.click("import-from-address", cx);
}

/// The line under the address's field.
fn said(w: &Opened, cx: &mut TestAppContext) -> Option<String> {
    w.read(cx, |t| match &t.from_address.state {
        from_address::Fetching::NotTaken(n) => Some(n.said()),
        from_address::Fetching::Said(s) => Some(s.clone()),
        _ => None,
    })
}

#[gpui_kit::test]
fn a_profile_from_an_address_is_taken_as_a_file_is(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let address = "https://vpn.initech.example/assets/client.ovpn";
    ovpn_fetch::fake::answer(
        address,
        Ok(Got {
            text: PROFILE.into(),
            remote: "gw.initech.example".into(),
            from: Host("vpn.initech.example".into()),
        }),
    );
    let w = open(cx);
    import_from(&w, address, cx);
    assert_eq!(w.read(cx, |t| t.protocol), "openvpn");
    assert!(
        !w.read(cx, |t| t.from_address.shown),
        "Gateway's place again"
    );
    assert!(w.shown("ovpn-gateway", cx), "the profile's gateway, shown");
    assert!(
        w.shown("import-ovpn", cx),
        "Import .ovpn… back in the heading"
    );
    assert_eq!(
        w.read(cx, |t| match &t.profile_note {
            Some(import::ProfileNote::Imported(s)) => s.clone(),
            _ => String::new(),
        }),
        "From vpn.initech.example. Crake keeps its own copy, which only its service can read."
    );
    assert_eq!(
        w.view
            .read_with(cx, |t, cx| t.name.read(cx).value().to_string()),
        "Client",
        "a name from the file the address ends in"
    );
    w.click("next", cx);
    w.click("next", cx);
    w.click("next", cx);
    let fields = w.added();
    let (protocol, gateway, profile) =
        // practices-allow types: the fields as craked sends them over D-Bus, text by text
        (&fields["protocol"], &fields["gateway"], &fields["profile"]);
    assert_eq!(protocol, "openvpn");
    assert_eq!(gateway, "gw.initech.example");
    assert_eq!(profile, PROFILE);
    assert!(
        !fields.values().any(|v| v.contains("assets/client.ovpn")),
        "the address isn't kept: {fields:?}"
    );
}

#[gpui_kit::test]
fn a_sign_in_page_offers_the_browser_and_the_file(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let address = "https://vpn.globex.example/client.ovpn";
    let host = Host("vpn.globex.example".into());
    ovpn_fetch::fake::answer(address, Err(NotTaken::WebPage(host)));
    let w = open(cx);
    import_from(&w, address, cx);
    assert_eq!(
        said(&w, cx).as_deref(),
        Some(
            "vpn.globex.example sent a web page, not a profile. It may want you to sign in first: get the profile in your browser, then import the file."
        )
    );
    assert!(w.shown("open-address", cx), "Open it in your browser");
    assert!(w.shown("import-file-instead", cx), "Import the file…");
    assert_eq!(w.read(cx, |t| t.protocol), "auto", "nothing taken");
    assert!(w.read(cx, |t| t.ovpn.is_none()));
}

#[gpui_kit::test]
fn an_address_that_isnt_https_is_never_asked(cx: &mut TestAppContext) {
    // No fake answer: asking would fail the test.
    let w = open(cx);
    import_from(&w, "http://vpn.acme.example/client.ovpn", cx);
    assert_eq!(
        said(&w, cx).as_deref(),
        Some("Crake takes profiles from https addresses only, which nobody on the way can change.")
    );
}

#[gpui_kit::test]
fn continue_asks_for_the_profile_first_or_a_gateway(cx: &mut TestAppContext) {
    let w = open(cx);
    w.type_into(|t| t.name.clone(), "Initech", cx);
    w.click("import-ovpn", cx);
    w.click("import-address", cx);
    w.click("next", cx);
    assert_eq!(w.read(cx, |t| t.step), 1, "the profile first");
    assert_eq!(
        said(&w, cx).as_deref(),
        Some("Import the profile first, or type a gateway instead.")
    );
    w.click("type-gateway", cx);
    assert!(!w.read(cx, |t| t.from_address.shown));
    assert!(w.shown("import-ovpn", cx), "Gateway and its import back");
    assert_eq!(
        w.view.read_with(cx, |t, cx| t
            .from_address
            .field
            .read(cx)
            .value()
            .to_string()),
        "",
        "the address forgotten"
    );
}

/// OpenVPN chosen, no OpenVPN 3 profiles: the Profile slot's button opens
/// the same list.
#[gpui_kit::test]
fn the_profile_slot_offers_an_address_too(cx: &mut TestAppContext) {
    let w = open(cx);
    w.click(("protocol", super::tests::OPENVPN), cx);
    w.view.update(cx, |t, cx| {
        t.profiles.clear();
        cx.notify();
    });
    w.click("import-ovpn", cx);
    w.click("import-address", cx);
    assert!(w.shown("import-from-address", cx));
    assert!(w.shown("type-gateway", cx));
}

/// Edit: an OpenVPN tunnel's profile can be taken again from its address.
#[gpui_kit::test]
fn an_openvpn_tunnel_edited_takes_a_profile_from_an_address(cx: &mut TestAppContext) {
    let mut initech = crate::client::Tunnel {
        name: "initech".into(),
        display: "Initech".into(),
        gateway: "gw.initech.example".into(),
        protocol: "openvpn".into(),
        ..Default::default()
    };
    initech.own.insert("display_name".into(), "Initech".into());
    initech.own.insert("protocol".into(), "openvpn".into());
    initech
        .own
        .insert("gateway".into(), "gw.initech.example".into());
    let w = open_editing(cx, Some(initech));
    assert!(w.shown("import-ovpn", cx), "Import .ovpn… in Edit");
    w.click("import-ovpn", cx);
    w.click("import-address", cx);
    assert!(w.shown("import-from-address", cx));
}
