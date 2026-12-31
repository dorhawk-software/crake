//! "Add a host" as it slides open.

use super::*;

/// A frame at 60 Hz, and more of them than the form takes to open.
const FRAME: std::time::Duration = std::time::Duration::from_millis(16);
const FRAMES_TO_OPEN: usize = 60;

fn draw(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..FRAMES_TO_OPEN {
        cx.executor().advance_clock(FRAME);
        cx.update_window(window, |_, window, cx| window.simulate_next_frame(cx))
            .unwrap();
        cx.run_until_parked();
    }
}

/// The whole form is in view once it has opened: until 2026-12-31 the window
/// scrolled down to it once, before it had any height, and its button was
/// cut off.
#[gpui_kit::test]
fn add_a_host_opens_in_view(cx: &mut TestAppContext) {
    let w = open(cx);
    w.click("add-host", cx);
    draw(w.window, cx);
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        let (send, body) = (window.find("send"), window.find("body"));
        assert!(
            send.bounds().bottom() <= body.bounds().bottom(),
            "Send ends at {:?}, the window's part that scrolls at {:?}",
            send.bounds().bottom(),
            body.bounds().bottom()
        );
    })
    .unwrap();
    assert!(
        !w.view.read_with(cx, |d, _| d.reveal_add.get()),
        "still held at its end once open"
    );
}
