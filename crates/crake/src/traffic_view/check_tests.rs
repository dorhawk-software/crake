//! "Check a host" in the window: typed or picked, asked of craked, and
//! what came of it (design/proposals/why-a-name-fails.html, A).

use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use super::tests::{Opened, open};
use super::*;
use crate::client::{CheckReply, NotChecked};

/// What craked was asked to check, and where its answer goes.
struct Asked {
    text: String,
    reply: CheckReply,
}

impl Opened {
    fn type_host(&self, text: &str, cx: &mut TestAppContext) {
        let field = self
            .view
            .read_with(cx, |view, _| view.checking.field.clone());
        cx.update_window(self.window, |_, window, cx| {
            field.update(cx, |f, cx| f.focus(window, cx));
            window.render_frame(cx);
            window.input(text, cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    fn enter(&self, cx: &mut TestAppContext) {
        cx.update_window(self.window, |_, window, cx| window.press("enter", cx))
            .unwrap();
        cx.run_until_parked();
    }

    fn says(&self, cx: &mut TestAppContext) -> String {
        self.view
            .read_with(cx, |view, cx| view.checking.field.read(cx).value())
            .to_string()
    }

    /// What craked was asked to check, if anything.
    fn asked(&self) -> Option<Asked> {
        while let Ok(request) = self.requests.try_recv() {
            if let Request::Check(text, reply) = request {
                return Some(Asked { text, reply });
            }
        }
        None
    }
}

#[gpui_kit::test]
fn a_typed_name_is_checked_and_its_result_copied(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    w.type_host("portal.nordbank.example", cx);
    assert!(
        !w.shows("traffic-paused", cx),
        "the first connection isn't what was typed"
    );
    w.enter(cx);
    assert!(w.shows("check-underway", cx));
    let Asked { text, reply } = w.asked().expect("craked is asked");
    assert_eq!(text, "portal.nordbank.example");
    w.click("check", cx);
    assert!(w.asked().is_none(), "once is enough");

    reply.try_send(Ok(check_samples::of(&text))).unwrap();
    cx.run_until_parked();
    assert!(w.shows("checked", cx));
    w.click("copy-check", cx);
    let copied = cx.read_from_clipboard().unwrap().text().unwrap();
    assert!(
        copied.contains("Nordbank\u{2019}s DNS (10.60.0.53): No answer"),
        "{copied}"
    );
}

/// The longest answer: a tunnel with a long name, and several of them
/// tried. It scrolls in its place, beside the list, to its last line.
#[gpui_kit::test]
fn a_long_answer_is_read_to_its_end(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    w.type_host("portal.nordbank.example", cx);
    w.enter(cx);
    let Asked { text, reply } = w.asked().unwrap();
    reply.try_send(Ok(check_samples::longest(&text))).unwrap();
    cx.run_until_parked();
    let (answer, list) = cx
        .update_window(w.window, |_, window, cx| {
            window.render_frame(cx);
            let down = gpui_kit::point(px(0.), px(-2000.));
            window.scroll("check-answer", gpui_kit::ScrollDelta::Pixels(down), cx);
            window.render_frame(cx);
            (
                window.find("checked").bounds(),
                window.find("destinations").bounds(),
            )
        })
        .unwrap();
    assert!(
        answer.size.height > list.size.height,
        "long enough to need it"
    );
    assert!(
        answer.bottom() <= list.bottom() + px(1.),
        "its last line is in view: {answer:?} beside {list:?}"
    );
}

/// Hosts come, go and change places every second: what someone typed stays.
#[gpui_kit::test]
fn live_rows_leave_the_field_alone(cx: &mut TestAppContext) {
    let w = open(cx);
    w.type_host("git.ac", cx);
    w.feed(cx);
    assert_eq!(w.says(cx), "git.ac");
}

/// A host picked on the left is explained as before, and in the field,
/// with its port where it isn't the usual one.
#[gpui_kit::test]
fn a_picked_host_is_in_the_field(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    assert_eq!(w.says(cx), "", "nobody picked one yet");
    w.click(("inspect", 0_usize), cx);
    assert_eq!(w.says(cx), "git.acme.internal");
    assert!(w.shows("traffic-paused", cx));
    let port_22 = w.model.read_with(cx, |m, _| {
        let rows = now::right_now(m, Instant::now());
        rows.iter().position(|r| r.to.port == 22).unwrap()
    });
    w.click(("inspect", port_22), cx);
    assert!(w.says(cx).ends_with(":22"), "{}", w.says(cx));
    w.click("check", cx);
    assert!(w.asked().unwrap().text.ends_with(":22"));
}

/// An answer that comes once the field says something else is to another
/// question.
#[gpui_kit::test]
fn a_late_answer_isnt_shown_for_another_name(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    w.type_host("git.acme.internal", cx);
    w.click("check", cx);
    let Asked { text, reply } = w.asked().unwrap();
    w.type_host("x", cx);
    assert!(!w.shows("check-underway", cx));
    reply.try_send(Ok(check_samples::of(&text))).unwrap();
    cx.run_until_parked();
    assert!(!w.shows("checked", cx));
}

#[gpui_kit::test]
fn what_craked_wont_check_is_said_under_the_field(cx: &mut TestAppContext) {
    let w = open(cx);
    w.enter(cx);
    w.click("check", cx);
    assert!(w.asked().is_none(), "nothing typed, nothing asked");
    w.type_host("expert", cx);
    w.click("check", cx);
    let Asked { reply, .. } = w.asked().unwrap();
    let message = "expert is a short name.".to_owned();
    reply.try_send(Err(NotChecked { message })).unwrap();
    cx.run_until_parked();
    assert!(w.shows("check-refused", cx));
}

/// A craked that's gone answers nothing: said, not waited for.
#[gpui_kit::test]
fn without_craked_it_says_so(cx: &mut TestAppContext) {
    let w = open(cx);
    w.type_host("git.acme.internal", cx);
    w.click("check", cx);
    drop(w.asked().unwrap());
    cx.run_until_parked();
    assert!(w.shows("check-refused", cx), "craked stopped meanwhile");
    w.type_host("x", cx);
    w.model.update(cx, |m, _| m.reachable = Some(false));
    w.click("check", cx);
    assert!(w.shows("check-refused", cx));
    assert!(w.asked().is_none());
}

/// It's needed most when nothing connects.
#[gpui_kit::test]
fn a_host_can_be_checked_with_nothing_connected(cx: &mut TestAppContext) {
    let w = open(cx);
    assert!(w.shows("check-field", cx));
    w.type_host("expenses.acme.example", cx);
    w.click("check", cx);
    let Asked { text, reply } = w.asked().unwrap();
    reply.try_send(Ok(check_samples::of(&text))).unwrap();
    cx.run_until_parked();
    assert!(w.shows("checked", cx));
}
