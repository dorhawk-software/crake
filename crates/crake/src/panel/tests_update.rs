//! A new version in the panel, headless (design/proposals/update-notification.html):
//! what its notice offers on each system, and each step after "Download
//! and install" (`update::step`, whose words its own tests check).

use std::path::PathBuf;

use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, TestAppContext, WindowOptions};

use super::*;
use crate::prefs::Prefs;
use crate::update::step::{Bytes, Got, Step};
use crate::update::{Act, How, Version, flow::Now};

struct Opened {
    window: AnyWindowHandle,
    model: Entity<Model>,
    requests: async_channel::Receiver<Request>,
}

/// The panel, with 99.1.0 out.
fn open(cx: &mut TestAppContext) -> Opened {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_global(Prefs {
            scratch: true,
            ..Prefs::default()
        });
    });
    let model = cx.new(|_| {
        let mut m = crate::model::demo();
        m.newest = Some("99.1.0".into());
        m
    });
    let (tx, requests) = async_channel::unbounded();
    let shown = model.clone();
    let (window, _) = cx.update(|cx| {
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            let motion = Motion::new(shown.read(cx));
            cx.new(|cx| Panel::new(shown, tx, motion, false, window, cx))
        })
        .expect("a window")
    });
    cx.run_until_parked();
    Opened {
        window,
        model,
        requests,
    }
}

impl Opened {
    fn click(&self, id: impl Into<gpui_kit::ElementId>, cx: &mut TestAppContext) -> Request {
        let id = id.into();
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
        })
        .unwrap();
        cx.run_until_parked();
        self.requests.try_recv().expect("a request")
    }

    fn shows(&self, id: impl Into<gpui_kit::ElementId>, cx: &mut TestAppContext) -> bool {
        let id = id.into();
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            window.try_find(id).is_some()
        })
        .unwrap()
    }

    /// The download at `step`, as `update::flow` sets it.
    fn at(&self, step: Step, cx: &mut TestAppContext) {
        cx.update(|cx| cx.default_global::<Now>().step = Some(step));
        self.model.update(cx, |_, cx| cx.notify());
    }
}

fn v() -> Version {
    Version("99.1.0".into())
}

/// Out: a Mac and Windows download and install it; Linux opens its page.
/// Not now stops it for that version; switched off in Settings, it's not
/// said.
#[gpui_kit::test]
fn a_new_version_is_offered_until_not_now(cx: &mut TestAppContext) {
    let w = open(cx);
    match (How::here(), w.click_first(cx)) {
        (How::Page, Request::OpenUrl(url)) => {
            assert_eq!(url, crate::versions::download("99.1.0"));
        }
        (How::Installs | How::Panel, Request::Update(Act::Download(got))) => {
            assert_eq!(got, v());
        }
        (how, other) => panic!("{how:?}: {other:?}"),
    }
    match w.click("Not now", cx) {
        Request::Update(Act::NotNow(got)) => assert_eq!(got, v()),
        other => panic!("{other:?}"),
    }
    cx.update(|cx| cx.global_mut::<Prefs>().check_versions = false);
    assert!(!w.shows("version", cx), "switched off");
}

impl Opened {
    /// The notice's first button, as this system words it.
    fn click_first(&self, cx: &mut TestAppContext) -> Request {
        match How::here() {
            How::Page => self.click("Open its page", cx),
            How::Installs | How::Panel => self.click("Download and install", cx),
        }
    }
}

/// While it downloads, Stop downloading; when it didn't come, Try again;
/// ready, Install now, unless a tunnel is connecting (G): then only Not now.
#[gpui_kit::test]
fn each_step_offers_what_can_be_done_then(cx: &mut TestAppContext) {
    let w = open(cx);
    let got = Got {
        came: Bytes(14_000_000),
        of: Some(Bytes(38_000_000)),
    };
    w.at(Step::Downloading(v(), got), cx);
    assert!(matches!(
        w.click("Stop downloading", cx),
        Request::Update(Act::StopDownloading)
    ));
    w.at(Step::DidntDownload(v(), got), cx);
    match w.click("Try again", cx) {
        Request::Update(Act::Download(again)) => assert_eq!(again, v()),
        other => panic!("{other:?}"),
    }
    let file = PathBuf::from("Crake-99.1.0.pkg");
    w.at(Step::Ready(v(), file.clone()), cx);
    assert!(matches!(
        w.click("Install now", cx),
        Request::Update(Act::InstallNow)
    ));
    w.model.update(cx, |m, cx| {
        m.signing_in.insert(m.tunnels[0].name.clone());
        cx.notify();
    });
    assert!(!w.shows("Install now", cx), "it waits for the sign-in");
    assert!(w.shows("Not now", cx));
    w.at(Step::Open(v(), file), cx);
    assert!(
        !w.shows("Not now", cx),
        "the installer is open: nothing to press"
    );
}
