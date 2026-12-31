//! A host's other names, folded into its row.

use super::*;

/// The sample's git.acme.internal, with two more names.
const GIT: usize = 0;

/// Where a row's button stands, top.
fn top(w: &Opened, id: impl Into<ElementId>, cx: &mut TestAppContext) -> f32 {
    f32::from(found(w, id, cx).expect("drawn").bounds().top())
}

fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..60 {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(16));
        cx.update_window(window, |_, window, cx| window.simulate_next_frame(cx))
            .unwrap();
        cx.run_until_parked();
    }
}

/// Opened, the rows below move down by the names' two lines and nothing
/// moves beside them; closed, all is where it was.
#[gpui_kit::test]
fn a_row_opens_to_all_its_names(cx: &mut TestAppContext) {
    let w = open(cx);
    settle(w.window, cx);
    let pin = |row: usize| ("pin", row);
    let (here, below) = (top(&w, pin(GIT), cx), top(&w, pin(GIT + 1), cx));
    assert_eq!(below - here, super::super::hosts::ROW_HEIGHT);
    w.click(("names-more", GIT), cx);
    settle(w.window, cx);
    assert_eq!(top(&w, pin(GIT), cx), here, "Pin stays");
    assert_eq!(top(&w, pin(GIT + 1), cx), below + 44.);
    w.click(("names-more", GIT), cx);
    settle(w.window, cx);
    assert_eq!(top(&w, pin(GIT + 1), cx), below);
}

/// Ten names in all; how many more is said on a line of its own.
#[gpui_kit::test]
fn a_host_with_forty_names_shows_ten(cx: &mut TestAppContext) {
    let w = open(cx);
    w.model.update(cx, |m, _| {
        let rows = m.host_rows.get_mut("acme").unwrap();
        let git = rows.iter_mut().find(|r| !r.also.is_empty()).unwrap();
        git.also = (1..40).map(|i| format!("site-{i}.acme.internal")).collect();
    });
    settle(w.window, cx);
    let below = top(&w, ("pin", GIT + 1), cx);
    w.click(("names-more", GIT), cx);
    settle(w.window, cx);
    assert!(found(&w, ("also-name", 8usize), cx).is_some());
    assert!(found(&w, ("also-name", 9usize), cx).is_none());
    assert_eq!(top(&w, ("pin", GIT + 1), cx), below + 220.);
}
