//! What may go through a tunnel, over its hosts, and "Change the list…".

use super::*;

/// The window of a tunnel with this mode and list.
// practices-allow types: New tunnel's word for the mode, as craked keeps it
fn open_in(mode: &'static str, cx: &mut TestAppContext) -> Opened {
    let w = open(cx);
    w.model.update(cx, |m, cx| {
        let acme = m.tunnels.iter_mut().find(|t| t.name == "acme").unwrap();
        acme.managed = false;
        acme.own = [("mode", mode), ("list", "**.acme.internal")]
            .map(|(field, value)| (field.to_owned(), value.to_owned()))
            .into();
        cx.notify();
    });
    cx.run_until_parked();
    w
}

/// Whether "Change the list…" is there.
fn offers_the_list(window: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.try_find("change-list").is_some()
    })
    .unwrap()
}

#[gpui_kit::test]
fn change_the_list_opens_it(cx: &mut TestAppContext) {
    let w = open_in("list", cx);
    w.click("change-list", cx);
    assert!(matches!(w.next(), Some(Request::ChangeList(t)) if t == "acme"));
}

/// A tunnel that learns has no list, and IT's isn't yours to change.
#[gpui_kit::test]
fn only_your_own_list_is_changed_here(cx: &mut TestAppContext) {
    let learns = open_in("learn", cx);
    assert!(!offers_the_list(learns.window, cx));
    let its = open_in("list", cx);
    its.model.update(cx, |m, cx| {
        let acme = m.tunnels.iter_mut().find(|t| t.name == "acme").unwrap();
        acme.managed = true;
        acme.learn = vec!["**.acme.internal".into()];
        cx.notify();
    });
    cx.run_until_parked();
    assert!(!offers_the_list(its.window, cx));
}
