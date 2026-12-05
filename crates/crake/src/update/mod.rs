//! A newer Crake, said and installed (design/proposals/update-notification.html;
//! asked for by the user 2026-12-03, its design chosen 2026-12-04: A, C, G,
//! E; docs/engineering/releases.md, "A notification, and Crake installs
//! it"). Where nothing else updates Crake, the daily check's version is
//! said by a system notification once, and once more a week later if it's
//! still not installed; then only the panel's notice says it. "Not now"
//! stops both for that version, and "Tell me when there's a new version"
//! alone switches them off (E). Never while a tunnel connects or signs in.

pub mod bird;
pub mod demo;
pub mod download;
pub mod flow;
pub mod install;
pub mod step;
pub mod told;

use gpui_kit::App;

use crate::Shell;
pub use flow::{Act, act};
pub use told::{Tell, Told, Version};

use std::time::SystemTime;

/// How long a held-back notification waits before it's looked at again
/// (a tunnel was connecting or signing in).
pub const HELD_LOOK: std::time::Duration = std::time::Duration::from_secs(60);

/// What this computer's notification offers (`told::Words`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// Crake downloads the installer and opens it: Windows.
    Installs,
    /// Its page has the package (a .deb or .rpm from a file, a Crake built
    /// by hand): Linux.
    Page,
    /// Words only, the panel's notice does the rest (A): the Mac.
    Panel,
}

impl How {
    pub const fn here() -> Self {
        if cfg!(windows) {
            Self::Installs
        } else if cfg!(target_os = "macos") {
            Self::Panel
        } else {
            Self::Page
        }
    }
}

/// The tunnel that connects or signs in now, if any: notifications and
/// the installer wait for it. A tunnel through another machine that waits
/// for its person, or for its machine, isn't connecting: it may wait for
/// days.
pub fn waits(model: &crate::model::Model) -> Option<step::Waits> {
    model
        .tunnels
        .iter()
        .find(|t| {
            let signing_in = model.signing_in.contains(&t.name);
            // practices-allow types: craked's word for the state, as client.rs keeps it
            let connecting = t.state == "connecting" && crate::model::machine::waits(t).is_none();
            signing_in || connecting
        })
        .map(|t| step::Waits(t.display.clone()))
}

/// The daily check's version, said by a notification when it's time
/// (`told::next`). True when one was held back because a tunnel connects
/// or signs in: look again soon.
pub fn tell(newest: Option<&Version>, now: SystemTime, cx: &mut App) -> bool {
    let Some(newest) = newest else {
        return false;
    };
    let busy = waits(cx.global::<Shell>().model.read(cx)).is_some();
    let prefs = cx.global::<crate::prefs::Prefs>();
    if !told::may_tell(newest, prefs.check_versions, &prefs.dismissed) {
        return false;
    }
    let Some(told::Next { tell, told }) = told::next(prefs.told.as_ref(), newest, now) else {
        return false;
    };
    if busy {
        return true;
    }
    let requests = cx.global::<Shell>().requests.clone();
    crate::notify::new_version(newest, tell, requests);
    let prefs = cx.global_mut::<crate::prefs::Prefs>();
    prefs.told = Some(told);
    prefs.save();
    false
}
