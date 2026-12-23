//! New tunnel, step 1: a .ovpn profile from an address
//! (design/proposals/ovpn-from-address.html, B, chosen by the user
//! 2026-12-07). Import .ovpn… opens a list, "A file on this computer…" or
//! "An address…"; the address takes Gateway's place with Import beside it
//! and "Type a gateway instead" under it. Nothing is fetched until Import
//! (an address may carry a one-time token). What comes back is taken as an
//! imported file is (`import.rs`); the address is never kept.

use std::time::Instant;

use super::*;
use crate::motion::HoverExt as _;
use crate::ovpn_fetch::{self, Address, Host, NotTaken};

/// Import .ovpn…'s list, wherever it opens (the window's one open list).
pub(super) const MENU: &str = "import-menu";

/// The address's field and how its import is going.
pub(super) struct FromAddress {
    pub field: Entity<InputState>,
    /// The field is where Gateway was.
    pub shown: bool,
    pub state: Fetching,
}

/// Where an import from an address is.
pub(super) enum Fetching {
    Idle,
    Getting {
        since: Instant,
        host: Host,
    },
    NotTaken(NotTaken),
    /// The address can't be asked, or Continue came first.
    Said(String),
}

impl FromAddress {
    /// `demo`: CRAKE_SHOW in demo mode, whose `:address`, `:address-getting`
    /// and `:address-page` draw the proposal's B states.
    // practices-allow types: CRAKE_SHOW, as the developer types it
    pub fn new(demo: Option<&str>, window: &mut Window, cx: &mut Context<NewTunnel>) -> Self {
        let field = cx.new(|cx| {
            InputState::new(window, cx).placeholder("https://vpn.example.com/client.ovpn")
        });
        let shown = demo.is_some_and(|v| v.contains(":address"));
        let host = || Host("vpn.initech.example".into());
        let state = match demo {
            Some(v) if v.contains(":address-page") => Fetching::NotTaken(NotTaken::WebPage(host())),
            Some(v) if v.contains(":address-getting") => Fetching::Getting {
                since: Instant::now(),
                host: host(),
            },
            _ => Fetching::Idle,
        };
        if shown {
            field.update(cx, |f, cx| {
                f.set_value("https://vpn.initech.example/assets/client.ovpn", window, cx);
                f.focus(window, cx);
            });
        }
        Self {
            field,
            shown,
            state,
        }
    }
}

/// The line under the field while the profile comes: seconds counted
/// after 2, as "Asking the gateway…" does.
pub(super) fn getting_said(host: &Host, since: std::time::Duration) -> String {
    let said = format!("Getting the profile from {host}\u{2026}");
    if since < super::server::SAY_SECONDS_AFTER {
        said
    } else {
        format!("{said} {} s", crate::head::second_counted(since))
    }
}

impl NewTunnel {
    /// "Import .ovpn…" (`label`), with its list under it when open: right
    /// edges together, `top` below the button's top.
    pub(super) fn import_button(
        &self,
        label: &'static str,
        height: Pixels,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let open = self.open_select == Some(MENU);
        let button = quiet("import-ovpn", label, height, t)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_select = if open { None } else { Some(MENU) };
                cx.notify();
            }))
            .test_support();
        let mut wrap = div().relative().flex_none().child(button);
        if open {
            // practices-allow types: the two rows' own ids, beside their words
            let item = |id: &'static str, text: &'static str| {
                div()
                    .id(id)
                    .px(px(12.))
                    .py(px(6.))
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .feedback()
                    .fill(t.panel, t.surface)
                    .child(text)
            };
            let menu = div()
                .absolute()
                .top(height + px(4.))
                .right_0()
                .min_w(px(200.))
                .py(px(4.))
                .bg(t.panel)
                .border_1()
                .border_color(t.line_strong)
                .rounded(px(6.))
                .text_size(px(14.))
                .text_color(t.ink)
                .child(
                    item("import-file", "A file on this computer\u{2026}")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_select = None;
                            this.choose_ovpn(cx);
                        }))
                        .test_support(),
                )
                .child(
                    item("import-address", "An address\u{2026}")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_select = None;
                            this.show_address(window, cx);
                        }))
                        .test_support(),
                );
            wrap = wrap.child(gpui_kit::deferred(menu.occlude()).with_priority(1));
        }
        wrap
    }

    /// "An address…": the field where Gateway was, ready to paste into.
    pub(super) fn show_address(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.from_address.shown = true;
        self.from_address.state = Fetching::Idle;
        self.problem = None;
        let field = self.from_address.field.clone();
        field.update(cx, |f, cx| f.focus(window, cx));
        cx.notify();
    }

    /// "Type a gateway instead": Gateway back, the address forgotten.
    fn hide_address(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.from_address.shown = false;
        self.from_address.state = Fetching::Idle;
        let field = self.from_address.field.clone();
        field.update(cx, |f, cx| f.set_value("", window, cx));
        cx.notify();
    }

    /// Continue while the field shows: the profile first.
    pub(super) fn address_first(&mut self) -> bool {
        if !self.from_address.shown {
            return false;
        }
        self.problem = None;
        self.from_address.state =
            Fetching::Said("Import the profile first, or type a gateway instead.".into());
        true
    }

    /// Import: fetch the profile at the address, off the window's thread.
    fn import_from_address(&mut self, cx: &mut Context<Self>) {
        if matches!(self.from_address.state, Fetching::Getting { .. }) {
            return;
        }
        let typed = self.from_address.field.read(cx).value().to_string();
        let address = match Address::parse(&typed) {
            Ok(address) => address,
            Err(said) => {
                self.from_address.state = Fetching::Said(said);
                cx.notify();
                return;
            }
        };
        self.from_address.state = Fetching::Getting {
            since: Instant::now(),
            host: address.host.clone(),
        };
        cx.notify();
        let task = cx.background_executor().spawn({
            let address = address.clone();
            async move { ovpn_fetch::fetch(&address) }
        });
        cx.spawn(async move |this, cx| {
            let done = task.await;
            let _ = this.update(cx, |this, cx| {
                match done {
                    Ok(got) => this.take_fetched(&address, got),
                    Err(not) => this.from_address.state = Fetching::NotTaken(not),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The profile read: taken as an imported file is.
    fn take_fetched(&mut self, address: &Address, got: ovpn_fetch::Got) {
        self.protocol = "openvpn";
        self.profile = None;
        self.ovpn = Some(import::Chosen {
            text: got.text,
            remote: got.remote,
            from_file: true,
        });
        self.problem = None;
        self.detecting = None;
        self.detect = Detect::Idle;
        self.group = None;
        if !self.custom_name {
            self.pending_name = Some(import::title_case(&address.file_name()));
        }
        self.profile_note = Some(import::ProfileNote::Imported(format!(
            "From {}. Crake keeps its own copy, which only its service can read.",
            got.from
        )));
        self.from_address.shown = false;
        self.from_address.state = Fetching::Idle;
    }

    /// Gateway's place while the address is asked for.
    pub(super) fn address_column(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let getting = matches!(self.from_address.state, Fetching::Getting { .. });
        let after = || div().mt(px(10.)).flex().gap(px(8.));
        div()
            .child(label("The profile\u{2019}s address"))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(field(&self.from_address.field, true, t).flex_1().min_w_0())
                    .child(
                        quiet("import-from-address", "Import", px(40.), t)
                            .when(getting, |b| b.cursor_default())
                            .on_click(cx.listener(|this, _, _, cx| this.import_from_address(cx)))
                            .test_support(),
                    ),
            )
            .child(
                after().child(
                    quiet("type-gateway", "Type a gateway instead", px(30.), t)
                        .on_click(cx.listener(|this, _, window, cx| this.hide_address(window, cx)))
                        .test_support(),
                ),
            )
            .children(self.address_note(t))
            .child(crate::motion::comes(
                "browser-way",
                matches!(&self.from_address.state, Fetching::NotTaken(n) if n.browser_helps()),
                self.browser_way(after(), t, cx),
            ))
    }

    /// How the import goes, under the field.
    fn address_note(&self, t: &Theme) -> Option<Div> {
        let line = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .mt(px(10.))
            .text_size(px(13.))
            .line_height(px(19.));
        match &self.from_address.state {
            Fetching::Idle => None,
            Fetching::Getting { since, host } => Some(
                line.text_color(t.muted)
                    .child(crate::head::under_way(t.ink, *since))
                    .child(getting_said(host, since.elapsed())),
            ),
            // Wrapped within the column, never past the window's edge.
            Fetching::NotTaken(not) => Some(
                line.text_color(t.ink)
                    .child(div().flex_1().min_w_0().child(not.said())),
            ),
            Fetching::Said(said) => Some(
                line.text_color(t.ink)
                    .child(div().flex_1().min_w_0().child(said.clone())),
            ),
        }
    }

    /// A web page came back: the browser can sign in, then a file.
    fn browser_way(&self, row: Div, t: &Theme, cx: &mut Context<Self>) -> Div {
        row.child(
            quiet("open-address", "Open it in your browser", px(30.), t)
                .on_click(cx.listener(|this, _, _, cx| {
                    let typed = this.from_address.field.read(cx).value().to_string();
                    if let Ok(address) = Address::parse(&typed) {
                        cx.open_url(address.as_typed());
                    }
                }))
                .test_support(),
        )
        .child(
            quiet("import-file-instead", "Import the file\u{2026}", px(30.), t)
                .on_click(cx.listener(|this, _, _, cx| this.choose_ovpn(cx)))
                .test_support(),
        )
    }
}
