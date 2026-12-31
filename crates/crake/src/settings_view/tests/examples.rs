//! Settings’ examples: what each shows, and that looking changes nothing.
use super::*;
#[gpui_kit::test]
fn example_tracks_order_policy_and_availability_without_profile_text(cx: &mut TestAppContext) {
    let w = open(cx, Section::Tunnels);
    w.model.update(cx, |m, cx| {
        m.tunnels
            .retain(|t| matches!(t.name.as_str(), "acme" | "nord"));
        for tunnel in &mut m.tunnels {
            tunnel.display = "Some other profile".into();
            tunnel.state = "connected".into();
        }
        m.settings.insert("order".into(), "nord\nacme".into());
        m.settings.insert("both".into(), "ask".into());
        cx.notify();
    });
    cx.run_until_parked();
    assert!(w.shown("Nordbank would carry it until you choose.", cx));
    w.model.update(cx, |m, cx| {
        m.settings.insert("order".into(), "acme\nnord".into());
        m.settings.insert("both".into(), "faster".into());
        cx.notify();
    });
    cx.run_until_parked();
    assert!(w.shown("Nordbank would carry it.", cx));
    w.model.update(cx, |m, cx| {
        m.settings.insert("both".into(), "first".into());
        cx.notify();
    });
    cx.run_until_parked();
    assert!(w.shown("ACME would carry it.", cx));
    w.model.update(cx, |m, cx| {
        m.tunnels
            .iter_mut()
            .find(|t| matches!(t.name.as_str(), "acme"))
            .unwrap()
            .state = "disconnected".into();
        cx.notify();
    });
    cx.run_until_parked();
    assert!(w.shown("Only Nordbank could carry it.", cx));
    w.model.update(cx, |m, cx| {
        for t in &mut m.tunnels {
            t.state = "disconnected".into();
        }
        cx.notify();
    });
    cx.run_until_parked();
    assert!(w.shown("no-example-route", cx));
    w.quiet();
}
