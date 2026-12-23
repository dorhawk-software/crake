use super::*;

#[gpui_kit::test]
fn history_selects_the_host_and_links_to_its_log_entry(cx: &mut TestAppContext) {
    let w = open(cx);
    let at = jiff::Timestamp::now();
    let target = learned(&w.rows(cx))[0].target.clone();
    w.model.update(cx, |model, cx| {
        let mut entry = model
            .log
            .iter()
            .find(|e| e.hosts.contains(&target))
            .unwrap()
            .clone();
        entry.ts = at.to_string();
        entry.tunnel = Some("acme".into());
        model.log = vec![entry];
        cx.notify();
    });
    w.click(("tab", 1usize), cx);
    w.click(("history-event", 0usize), cx);
    w.view.read_with(cx, |detail, _| {
        assert!(detail.tab == Tab::Learned);
        assert_eq!(detail.shown_host(), Some(target.as_str()));
    });
    w.click("history-log", cx);
    assert!(matches!(w.next(), Some(Request::LogAt(time)) if time == at));
    w.click("history-close", cx);
    assert!(
        w.view
            .read_with(cx, |detail, _| detail.shown_host().is_none()
                && detail.selected.is_none())
    );
}

#[gpui_kit::test]
fn retry_and_switch_off_are_separate_when_in_trouble(cx: &mut TestAppContext) {
    let w = open(cx);
    let shown = w.view.read_with(cx, |v, _| v.tunnel.clone());
    w.model.update(cx, |m, cx| {
        let tunnel = m.tunnels.iter_mut().find(|t| t.name == shown).unwrap();
        tunnel.state = "trouble".into();
        tunnel.why = "The gateway ended the session.".into();
        cx.notify();
    });
    w.click("retry", cx);
    assert!(matches!(w.next(), Some(Request::Switch(name,true)) if name == shown));
    w.click("switch", cx);
    assert!(matches!(w.next(), Some(Request::Switch(name,false)) if name == shown));
}
