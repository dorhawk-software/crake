//! A newer Crake (design/proposals/new-version.html): "updated, restart"
//! when a package updated craked, or "X is out" when asked and found; and
//! once updated, What's new (`whats_new`).

use super::*;
use crate::versions::{self, Notice};

/// What the notice says and what can be pressed on it.
struct Offer {
    text: String,
    presses: Vec<Press>,
}

enum Press {
    Restart,
    /// The page of the version that is out.
    Download(String),
    WhatsNew,
    /// The way out, and what it remembers.
    NotNow(Request),
}

impl Press {
    const fn label(&self) -> &'static str {
        match self {
            Self::Restart => "Restart",
            Self::Download(_) => "Download",
            Self::WhatsNew => "What\u{2019}s new",
            Self::NotNow(_) => "Not now",
        }
    }

    /// A notice's shape (DESIGN.md): a quiet box, and a muted way out.
    fn button(&self, t: &Theme) -> Stateful<Div> {
        match self {
            Self::NotNow(_) => crate::controls::not_now(self.label(), t),
            _ => crate::controls::notice_box(self.label(), self.label(), t.line, t),
        }
    }

    fn request(self) -> Request {
        match self {
            Self::Restart => Request::Restart,
            Self::Download(page) => Request::OpenUrl(page),
            Self::WhatsNew => Request::WhatsNew,
            Self::NotNow(remembered) => remembered,
        }
    }
}

impl Panel {
    pub(super) fn version_notice(
        &self,
        model: &Model,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let prefs = cx.global::<crate::prefs::Prefs>();
        let newest = model.newest.as_deref().filter(|_| prefs.check_versions);
        let notice = versions::notice(model.service_version.as_deref(), newest, &prefs.dismissed);
        // One version notice at a time: Restart, then "X is out", then
        // What's new (design/proposals/whats-new.html), which waits.
        let offer = match notice {
            None => Offer {
                text: crate::whats_new::notice(prefs)?,
                presses: vec![Press::WhatsNew, Press::NotNow(Request::SeenVersion)],
            },
            Some(Notice::Restart(v)) => Offer {
                text: format!("Crake was updated to {v}. Restart it to finish."),
                presses: vec![Press::Restart],
            },
            Some(Notice::Out(v)) => Offer {
                text: format!("Crake {v} is out. You have {}.", versions::this()),
                presses: vec![
                    Press::Download(versions::download(&v)),
                    Press::NotNow(Request::Dismiss(versions::dismiss_key(&v))),
                ],
            },
        };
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
            .child(div().flex_1().min_w_0().child(offer.text));
        for press in offer.presses {
            let button = press.button(t);
            let request = press.request();
            note = note.child(
                button
                    .keys()
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.send(request.clone());
                    }))
                    .test_support(),
            );
        }
        Some(note)
    }
}
