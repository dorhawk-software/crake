//! Edit, a container's tunnel: the hosts its client's sign-in pages were
//! opened on, each with Forget, drawn as tunnel detail's host lists
//! (design/proposals/edit-sign-in-pages.html) (decided E with D,
//! design/proposals/sign-in-page-host.html, 2026-12-05: "listed in Edit,
//! under the command, each with Forget"). Pages on them open at once;
//! a forgotten one is asked about again (`signin_view::page`).

use crate::focus::Keys as _;
use crate::prefs::{PageHost, Prefs, TunnelName};
use crate::said::said;

use super::widgets::quiet;
use super::*;

impl NewTunnel {
    /// The list, when the tunnel being edited opened pages; nothing else.
    pub(super) fn opened_pages(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let tunnel = TunnelName(self.editing.clone()?);
        let hosts = cx.try_global::<Prefs>()?.pages.get(&tunnel)?.clone();
        let rows = hosts
            .0
            .into_iter()
            .enumerate()
            .map(|(i, host)| {
                let listed = Listed {
                    tunnel: tunnel.clone(),
                    host,
                };
                page_row(i, listed, t, cx)
            })
            .collect::<Vec<_>>();
        Some(
            div()
                .child(
                    div()
                        .mt(px(20.))
                        .mb(px(6.))
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Hosts whose sign-in pages open without asking"),
                )
                // Tunnel detail's host lists: lines above and below, its Forget.
                .child(div().border_t_1().border_b_1().border_color(t.line).children(rows))
                .child(
                    div()
                        .mt(px(6.))
                        .text_size(px(13.))
                        .line_height(px(19.))
                        .text_color(t.muted)
                        .child(said(
                            "Forget works at once, saved or not: Crake asks you again before it opens a page there. Nothing else changes.",
                        )),
                ),
        )
    }
}

/// A host listed, and the tunnel it's listed for.
struct Listed {
    tunnel: TunnelName,
    host: PageHost,
}

/// `login.nordbank.example`, with Forget.
fn page_row(i: usize, listed: Listed, t: &Theme, cx: &mut Context<NewTunnel>) -> Div {
    let Listed { tunnel, host } = listed;
    div()
        .flex()
        // A host on several lines keeps Forget by its first.
        .items_start()
        .gap(px(12.))
        .py(px(8.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font_family(fonts::MONO)
                .text_size(px(14.))
                .line_height(px(20.))
                .py(px(7.))
                .child(gpui_kit::SharedString::from(crate::theme::breakable(
                    &host.0,
                ))),
        )
        .child(
            quiet(("forget-page", i), "Forget", px(34.), t)
                .text_size(px(14.))
                .keys()
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.update_global::<Prefs, _>(|prefs, _| forget(&tunnel, &host, prefs));
                    cx.notify();
                }))
                .test_support(),
        )
}

/// A host forgotten: its next page is asked about.
fn forget(tunnel: &TunnelName, host: &PageHost, prefs: &mut Prefs) {
    if let Some(hosts) = prefs.pages.get_mut(tunnel) {
        hosts.0.retain(|h| h != host);
        if hosts.0.is_empty() {
            prefs.pages.remove(tunnel);
        }
    }
    prefs.save();
}
