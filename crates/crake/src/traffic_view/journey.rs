//! The Traffic window's steps in the journeys, the same on every system.

use std::time::Duration;

use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, AppContext, TestAppContext};

use super::Traffic;
use crate::journey_kit::{click, type_into, until};
use crake_proto::check::{Found, Way, When};

/// "Check a host": typed, and craked, asked, says it goes through a tunnel.
pub(crate) fn goes_through_a_tunnel(
    cx: &mut TestAppContext,
    traffic: AnyWindowHandle,
    host_text: &str,
) {
    let view = traffic
        .downcast::<Traffic>()
        .and_then(|w| w.root(cx).ok())
        .expect("the Traffic window");
    let field = view.read_with(cx, |view, _| view.checking.field.clone());
    type_into(cx, traffic, field, host_text);
    click(cx, traffic, "check");
    // As long as a DNS server and a host that don't answer take.
    let longest = Duration::from_secs(30);
    until(cx, "what came of checking the host", longest, |cx| {
        view.read_with(cx, |view, _| view.checking.found().is_some())
    });
    let found = view.read_with(cx, |view, _| view.checking.found().cloned());
    assert!(
        matches!(found, Some(Found::Goes(Way::Through(_), When::Now))),
        "{host_text}: {found:?}"
    );
}

/// The rules stay available even when the OS cannot list open connections.
pub(crate) fn traffic_details(cx: &mut TestAppContext, traffic: AnyWindowHandle) {
    click(cx, traffic, "traffic-details");
    click(cx, traffic, "tab-rules");
    cx.update_window(traffic, |_, window, cx| window.press("escape", cx))
        .unwrap();
    cx.run_until_parked();
}
