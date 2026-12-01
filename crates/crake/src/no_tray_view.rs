//! What brings the bird back, as Settings' row and the panel's note show it
//! (design/proposals/no-tray-after.html): a bordered button when Crake can
//! do it (switch the extension on, open GNOME's Extensions), or the command
//! to install it, on one line with Copy beside it ("Copied" for a moment).

use std::sync::Mutex;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClipboardItem, TestSupportExt, div, px};

use crate::Request;
use crate::focus::Keys as _;
use crate::no_tray::{OPEN_EXTENSIONS, Remedy, SWITCH_ON};
use crate::theme::Theme;
use crate::tray_host::Event;

/// How long "Copied" stays after Copy.
const COPIED_FOR: Duration = Duration::from_secs(3);
/// When the command was last copied (one command, wherever it's shown).
static COPIED: Mutex<Option<Instant>> = Mutex::new(None);

fn copied() -> bool {
    COPIED
        .lock()
        .is_ok_and(|at| at.is_some_and(|at| at.elapsed() < COPIED_FOR))
}

/// The remedy's control, or none when there's nothing to press.
pub fn remedy(
    remedy: &Remedy,
    requests: &async_channel::Sender<Request>,
    t: &Theme,
) -> Option<AnyElement> {
    match remedy {
        Remedy::SwitchOn(id) => Some(
            button(
                "no-tray-switch",
                SWITCH_ON,
                t,
                requests,
                Event::SwitchOn(id.clone()),
            )
            .into_any_element(),
        ),
        Remedy::Refused(_) => Some(
            button(
                "no-tray-extensions",
                OPEN_EXTENSIONS,
                t,
                requests,
                Event::OpenExtensions,
            )
            .into_any_element(),
        ),
        Remedy::Install(Some(command)) => Some(chip(command, t).into_any_element()),
        _ => None,
    }
}

fn button(
    id: &'static str,
    label: &'static str,
    t: &Theme,
    requests: &async_channel::Sender<Request>,
    event: Event,
) -> impl IntoElement + use<> {
    let requests = requests.clone();
    crate::controls::notice_box(id, label, t.line, t)
        .keys()
        .on_click(move |_, _, _| {
            requests.send_blocking(Request::NoTray(event.clone())).ok();
        })
        .test_support()
}

/// The command, Copy beside it ("Copied" for a moment after).
fn chip(command: &str, t: &Theme) -> impl IntoElement + use<> {
    let text = command.to_owned();
    let done = copied();
    let copy = crate::controls::notice_box(
        "no-tray-copy",
        if done { "Copied" } else { "Copy" },
        t.line,
        t,
    )
    .when(done, |b| b.text_color(t.muted))
    .keys()
    .on_click(move |_, _, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        if let Ok(mut at) = COPIED.lock() {
            *at = Some(Instant::now());
        }
        cx.refresh_windows();
        cx.spawn(async move |cx| {
            cx.background_executor().timer(COPIED_FOR).await;
            cx.update(|cx| cx.refresh_windows());
        })
        .detach();
    })
    .test_support();
    div()
        .w_full()
        .flex()
        .gap(px(8.))
        .child(crate::controls::command_box(
            "no-tray-command",
            command.to_owned(),
            t.line,
            t.panel,
        ))
        .child(copy)
}
