//! A container's client asks to open a sign-in page (decided E with D,
//! design/proposals/sign-in-page-host.html, 2026-12-05): a page on a host
//! its tunnel opened before opens at once; one on a new host is asked
//! about first, saying when it's on another domain than before, and
//! remembered once opened (`prefs::Prefs::pages`). E's opening at once on
//! the tunnel's own gateway waits for clients Crake knows (not yet: every
//! container's client is D, docs/engineering/another-machine.md).

use crake_proto::link::page::Page;

use std::collections::BTreeMap;

use crate::link::ContainerName;
use crate::prefs::{PageHost, PageHosts, Prefs, TunnelName};
use crate::signin::PageAsked;

use super::*;

impl SignIn {
    /// A container's client's page, its way back made: opened at once on
    /// a host its tunnel opened before, asked about otherwise.
    pub(super) fn page(
        &mut self,
        page: Page,
        container: ContainerName,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let opened = self.opened(&cx.global::<Prefs>().pages);
        let Some(asked) = unopened(&page, container, &opened) else {
            self.open(&page, cx);
            return;
        };
        window.focus(&self.dont_connect, cx);
        self.stage = Stage::Asking(Prompt {
            ask: Ask::OpenPage(asked),
            label: String::new(),
            words: None,
            refused: false,
        });
    }

    /// The hosts this tunnel's pages were opened on.
    fn opened(&self, pages: &BTreeMap<TunnelName, PageHosts>) -> PageHosts {
        pages
            .get(&TunnelName(self.spec.tunnel.clone()))
            .cloned()
            .unwrap_or_default()
    }

    /// The page in the person's browser (the relay can't open it).
    fn open(&mut self, page: &Page, cx: &mut Context<Self>) {
        cx.open_url(page.address());
        self.stage = Stage::Browser {
            url: page.address().to_owned(),
            browser: crate::sys::browser_name(),
        };
    }

    /// "Open the page": remembered for this tunnel, then opened.
    fn open_page(&mut self, page: &Page, cx: &mut Context<Self>) {
        let tunnel = TunnelName(self.spec.tunnel.clone());
        let host = PageHost::of(page);
        cx.update_global::<Prefs, _>(|prefs, _| {
            prefs.pages.entry(tunnel).or_default().add(host);
            prefs.save();
        });
        self.open(page, cx);
        cx.notify();
    }

    /// "The client in nordbank-vpn asks to open a page" (D, the first
    /// time), or "Nordbank's sign-in page is on a new host" (D, later, on
    /// another domain): the host in a box of its own, in mono and ink;
    /// both buttons quiet, Don't connect where the keyboard starts.
    pub(super) fn page_question(
        &self,
        asked: &PageAsked,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let words = self.page_words(asked);
        let to_open = asked.page.clone();
        div()
            .flex()
            .flex_col()
            .child(title(words.heading))
            .child(para(words.sentence, t.ink))
            .child(asked_host(&asked.page, t))
            .child(
                // Both quiet, as the certificate question's: neither urged.
                buttons()
                    .child(
                        button("open-page", "Open the page", Look::Quiet, t)
                            .keys()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_page(&to_open, cx);
                            }))
                            .test_support(),
                    )
                    .child(
                        button("no", "Don\u{2019}t connect", Look::Quiet, t)
                            .track_focus(&self.dont_connect)
                            .keys()
                            .on_click(cx.listener(|this, _, _, cx| this.cancel(cx)))
                            .test_support(),
                    ),
            )
    }

    /// The question's title and sentence.
    fn page_words(&self, asked: &PageAsked) -> PageWords {
        let display = &self.spec.display;
        match &asked.moved_from {
            Some(before) => PageWords {
                heading: format!("{display}\u{2019}s sign-in page is on a new host"),
                sentence: format!(
                    "Until now it was on {}; this one is a different domain. Open it only if your IT says {display}\u{2019}s sign-in moved.",
                    before.0
                ),
            },
            None => PageWords {
                heading: format!("The client in {} asks to open a page", asked.container.0),
                sentence: format!(
                    "Crake opens it in {} when you say so, and pages on this host next time without asking. Open it only if you meant to sign in to {display} now.",
                    crate::sys::browser_name()
                ),
            },
        }
    }
}

/// The page question's title and sentence.
struct PageWords {
    heading: String,
    sentence: String,
}

/// The host asked about, in a box of its own, in mono and ink: a host to
/// judge, not a fingerprint to skim.
fn asked_host(page: &Page, t: &Theme) -> impl IntoElement {
    div()
        .id("asked-host")
        .mt(px(12.))
        .py(px(10.))
        .px(px(12.))
        .rounded(px(8.))
        .bg(t.surface)
        .font_family(fonts::MONO)
        .text_size(px(14.))
        .line_height(px(20.))
        .text_color(t.ink)
        .child(gpui_kit::SharedString::from(crate::theme::breakable(
            page.host(),
        )))
        .test_support()
}

/// The question for a page on a host this tunnel hasn't opened; none for
/// one it has.
fn unopened(page: &Page, container: ContainerName, opened: &PageHosts) -> Option<PageAsked> {
    let host = PageHost::of(page);
    if opened.has(&host) {
        return None;
    }
    let moved_from = opened
        .last()
        .filter(|_| !opened.0.iter().any(|h| same_domain(h, &host)))
        .cloned();
    Some(PageAsked {
        page: page.clone(),
        container,
        moved_from,
    })
}

/// Both hosts under one registered domain (nordbank.example), as the
/// public suffix list tells it, as browsers do.
fn same_domain(a: &PageHost, b: &PageHost) -> bool {
    domain(&a.0) == domain(&b.0)
}

/// The registered domain a host is under; an address, or a name the list
/// can't place, is its own.
// practices-allow types: a host as an address wrote it, read here only
fn domain(host: &str) -> String {
    psl::domain_str(&host.to_ascii_lowercase())
        .unwrap_or(host)
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host(name: &str) -> PageHost {
        PageHost(name.to_owned())
    }

    #[test]
    fn hosts_under_one_registered_domain_are_one_domain() {
        assert!(same_domain(
            &host("login.nordbank.example"),
            &host("sso.nordbank.example")
        ));
        assert!(!same_domain(
            &host("login.nordbank.example"),
            &host("sso.nordbank-login.example")
        ));
        // co.uk is a suffix: two companies under it are two domains.
        assert!(!same_domain(
            &host("login.nordbank.co.uk"),
            &host("login.globex.co.uk")
        ));
        assert!(same_domain(&host("[2001:db8::1]"), &host("[2001:db8::1]")));
    }
}
