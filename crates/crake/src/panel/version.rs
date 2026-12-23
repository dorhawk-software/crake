//! A newer Crake (design/proposals/new-version.html and
//! update-notification.html): "updated, restart" when a package updated
//! craked; "X is out" when asked and found, then its download, its check
//! and its installer (`update`); and once updated, What's new
//! (`whats_new`). Each with the bird before it.

use super::*;
use crate::update::step::{self, Press};
use crate::update::{Act, How, Version, flow::Now};
use crate::versions::{self, Notice};

/// The one-line notices: what they say and what can be pressed.
struct Offer {
    text: String,
    presses: Vec<Line>,
}

enum Line {
    Restart,
    WhatsNew,
    /// What's new's way out: this version seen.
    NotNow,
}

impl Line {
    const fn label(&self) -> &'static str {
        match self {
            Self::Restart => "Restart",
            Self::WhatsNew => "What\u{2019}s new",
            Self::NotNow => "Not now",
        }
    }

    const fn request(&self) -> Request {
        match self {
            Self::Restart => Request::Restart,
            Self::WhatsNew => Request::WhatsNew,
            Self::NotNow => Request::SeenVersion,
        }
    }
}

/// A notice's buttons (DESIGN.md): a quiet box, and a muted way out.
enum Shape {
    Box,
    WayOut,
}

fn button(label: &'static str, shape: Shape, t: &Theme) -> crate::motion::Hover {
    use crate::motion::HoverExt as _;
    match shape {
        Shape::WayOut => crate::controls::not_now(label, t).feedback(),
        Shape::Box => crate::controls::notice_box(label, label, t.line, t),
    }
}

const fn line_shape(line: &Line) -> Shape {
    match line {
        Line::NotNow => Shape::WayOut,
        Line::Restart | Line::WhatsNew => Shape::Box,
    }
}

const fn shape(press: &Press) -> Shape {
    match press {
        Press::NotNow => Shape::WayOut,
        _ => Shape::Box,
    }
}

/// What a press on a new version's notice asks for.
fn request(press: &Press, v: &Version) -> Request {
    match press {
        Press::DownloadAndInstall | Press::TryAgain => Request::Update(Act::Download(v.clone())),
        Press::OpenItsPage => Request::OpenUrl(versions::download(&v.0)),
        Press::StopDownloading => Request::Update(Act::StopDownloading),
        Press::InstallNow => Request::Update(Act::InstallNow),
        Press::NotNow => Request::Update(Act::NotNow(v.clone())),
    }
}

impl Panel {
    pub(super) fn version_notice(
        &self,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let prefs = cx.global::<crate::prefs::Prefs>();
        let newest = model.newest.as_deref().filter(|_| prefs.check_versions);
        let notice = versions::notice(model.service_version.as_deref(), newest, &prefs.dismissed);
        // One version notice at a time: Restart, then "X is out", then
        // What's new (design/proposals/whats-new.html), which waits.
        let offer = match notice {
            None => Offer {
                text: crate::whats_new::notice(prefs)?,
                presses: vec![Line::WhatsNew, Line::NotNow],
            },
            Some(Notice::Restart(v)) => Offer {
                text: format!("Crake was updated to {v}. Restart it to finish."),
                presses: vec![Line::Restart],
            },
            Some(Notice::Out(v)) => return Some(self.out(Version(v), model, t, cx)),
        };
        Some(self.line(offer, t, cx).into_any_element())
    }

    /// Restart and What's new: one line, the bird before it.
    fn line(&self, offer: Offer, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let since = std::time::Instant::now();
        let mut note = div()
            .id("version")
            .mx(px(18.))
            .mb(px(10.))
            .px(px(12.))
            .py(px(10.))
            .rounded(px(8.))
            .bg(t.surface)
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(px(13.))
            .child(crate::update::bird::bird(step::Bird::Still, since, t))
            .child(div().flex_1().min_w_0().child(offer.text));
        for press in offer.presses {
            let request = press.request();
            note = note.child(
                button(press.label(), line_shape(&press), t)
                    .keys()
                    .on_click(cx.listener(move |this, _, _, _| this.send(request.clone())))
                    .test_support(),
            );
        }
        note
    }

    /// A version that is out, and where its download and installer are
    /// (DESIGN.md's notice shape: the bird, a title at 600, a line, the
    /// buttons under them).
    fn out(&self, v: Version, model: &Model, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let now = cx.try_global::<Now>();
        let since = now.map_or_else(std::time::Instant::now, |n| n.since);
        let notice = match now.and_then(Now::step).filter(|s| *s.version() == v) {
            Some(s) => step::notice(s, crate::update::waits(model).as_ref()),
            None => step::out(&v, versions::this(), How::here()),
        };
        let mut buttons = div()
            .mt(px(8.))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.));
        for press in &notice.presses {
            let request = request(press, &v);
            buttons = buttons.child(
                button(press.label(), shape(press), t)
                    .keys()
                    .on_click(cx.listener(move |this, _, _, _| this.send(request.clone())))
                    .test_support(),
            );
        }
        div()
            .id("version")
            .mx(px(18.))
            .mb(px(10.))
            .px(px(12.))
            .py(px(10.))
            .rounded(px(8.))
            .bg(t.surface)
            .flex()
            .gap(px(10.))
            .text_size(px(13.))
            .line_height(px(20.))
            .child(crate::update::bird::bird(notice.bird, since, t))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(notice.title),
                    )
                    .child(div().mt(px(1.)).text_color(t.muted).child(notice.body))
                    .when(!notice.presses.is_empty(), |d| d.child(buttons)),
            )
            .into_any_element()
    }
}
