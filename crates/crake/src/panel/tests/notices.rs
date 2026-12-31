use super::*;

#[gpui_kit::test]
fn refused_sign_in_can_open_diagnostics_without_reconnecting(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    w.model.update(cx, |m, cx| {
        let t = &mut m.tunnels[0];
        t.state = "trouble".into();
        t.why = crake_proto::trouble::SIGN_IN_REFUSED.into();
        cx.notify();
    });
    cx.run_until_parked();
    assert!(matches!(
        w.click(("diagnostics", 0usize), cx),
        Request::Diagnostics
    ));
    assert!(w.requests.try_recv().is_err());
}

#[gpui_kit::test]
fn an_unreachable_service_hides_stale_choices(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    w.model.update(cx, |m, cx| {
        *m = crate::model::demo_moment(m.clone(), "short");
        m.reachable = Some(false);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(!w.shows_element(("question-use", 0usize), cx));
    assert!(!w.shows_element(("switch", 0usize), cx));
    w.model.update(cx, |m, cx| {
        m.reachable = Some(true);
        cx.notify()
    });
    cx.run_until_parked();
    assert!(w.shows_element(("question-use", 0usize), cx));
}

#[gpui_kit::test]
fn expired_tunnel_offers_sign_in_without_changing_its_neighbour(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    w.model.update(cx, |m, cx| {
        let t = &mut m.tunnels[0];
        t.state = "trouble".into();
        t.why = crake_proto::trouble::SIGN_IN_RAN_OUT.into();
        cx.notify();
    });
    cx.run_until_parked();
    assert!(w.shows_element(("reconnect", 0usize), cx));
    let expected = w.model.read_with(cx, |m, _| m.tunnels[0].name.clone());
    assert!(
        matches!(w.click(("reconnect",0usize),cx),Request::Switch(name,true) if name==expected)
    );
    assert!(w.requests.try_recv().is_err());
}

#[gpui_kit::test]
fn paths_reverse_without_a_route_request(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    w.model.update(cx, |m, cx| {
        *m = crate::model::demo_moment(m.clone(), "back");
        m.tunnels
            .retain(|t| matches!(t.name.as_str(), "acme" | "nord"));
        cx.notify();
    });
    cx.run_until_parked();
    assert!(w.shows_element(("paths", 0usize), cx));
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        assert!(
            window.find(("paths", 0usize)).bounds().size.width < gpui_kit::px(130.),
            "the impact link must leave the empty part of its row inactive"
        );
    })
    .unwrap();
    cx.update_window(w.window, |_, window, cx| {
        for _ in 0..3 {
            window.click(("paths", 0usize), cx);
            window.render_frame(cx);
        }
    })
    .unwrap();
    assert!(w.shows_element(("impact", 0usize), cx));
    assert!(w.requests.try_recv().is_err());
    assert!(
        matches!(w.click(("stop-retry",0usize),cx),Request::Switch(name,false) if name=="acme")
    );
}

#[gpui_kit::test]
fn leaving_a_test_does_not_send_the_host(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    w.model.update(cx, |m, cx| {
        m.log
            .retain(|e| e.message == "Sent git.acme.internal through ACME.");
        m.log[0].kind = crake_proto::LogKind::Asked;
        cx.notify();
    });
    cx.run_until_parked();
    assert!(w.shows_element(("leave", 0usize), cx));
    assert!(
        matches!(w.click(("leave",0usize),cx),Request::Dismiss(key) if key.starts_with("leave:"))
    );
    assert!(w.requests.try_recv().is_err());
}
