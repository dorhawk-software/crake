//! A new version's notice in demo mode, for checking the panel against
//! design/proposals/update-notification.html:
//! `CRAKE_DEMO=1 CRAKE_SHOW=version:<step>`, 0.21.0 out.

use std::path::PathBuf;

use gpui_kit::App;
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error;

use super::Version;
use super::flow::Now;
use super::step::{Bytes, Got, Step};
use crate::Shell;

/// The proposal's mocks, one per step.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Shown {
    Out,
    Downloading,
    Failed,
    Broken,
    Ready,
    /// Ready, while ACME connects (G).
    Waits,
    Open,
}

/// The proposal's numbers: 14 of 38 MB.
// literal: the proposal's mock (its sizes)
const GOT: Got = Got {
    came: Bytes(14_200_000),
    of: Some(Bytes(37_900_000)),
};

pub fn show(cx: &mut App) {
    let Some(shown) = std::env::var("CRAKE_SHOW")
        .ok()
        .and_then(|v| v.strip_prefix("version:").map(str::to_owned))
        .and_then(|v| Shown::deserialize(IntoDeserializer::<Error>::into_deserializer(v)).ok())
    else {
        return;
    };
    let v = Version("0.21.0".into());
    let file = PathBuf::from("Crake-0.21.0.pkg");
    let step = match shown {
        Shown::Out => None,
        Shown::Downloading => Some(Step::Downloading(v.clone(), GOT)),
        Shown::Failed => Some(Step::DidntDownload(v.clone(), GOT)),
        Shown::Broken => Some(Step::NotWhole(v.clone())),
        Shown::Ready | Shown::Waits => Some(Step::Ready(v.clone(), file)),
        Shown::Open => Some(Step::Open(v.clone(), file)),
    };
    cx.default_global::<Now>().step = step;
    let model = cx.global::<Shell>().model.clone();
    model.update(cx, |m, cx| {
        m.newest = Some(v.0);
        if matches!(shown, Shown::Waits)
            && let Some(acme) = m.tunnels.first_mut()
        {
            acme.state = "connecting".into();
        }
        cx.notify();
    });
    crate::windows::toggle_panel(None, cx);
}
