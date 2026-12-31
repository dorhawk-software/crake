//! D2's protocol guide. The list previews; only the guide commits.
use super::families::{FAMILIES, Family, Protocol, Scene};
use super::*;
use crate::motion::HoverExt as _;

/// Between the apps and the chosen one's guide; the list's scrollbar
/// stands in the middle of it.
const GAP: f32 = 20.;

struct FamilyList {
    list: Stateful<Div>,
    empty: bool,
}

impl NewTunnel {
    pub(super) fn browse(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.problem = None;
        self.open_select = None;
        self.protocols_open = true;
        self.reveal_preview.set(true);
        self.preview_index = FAMILIES
            .iter()
            .position(|f| f.wire == self.protocol)
            .unwrap_or_default();
        self.query.update(cx, |q, cx| {
            q.set_value("", window, cx);
            q.focus(window, cx);
        });
        cx.notify();
    }

    pub(super) fn leave_guide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.protocols_open = false;
        let target = if !self.has_gateway_input() {
            &self.name
        } else {
            &self.gateway
        };
        target.update(cx, |f, cx| f.focus(window, cx));
        cx.notify();
    }

    fn apply_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let family = &FAMILIES[self.preview_index];
        if !family.matches(&self.query.read(cx).value()) {
            return;
        }
        let changed = self.protocol != family.wire;
        self.protocol = family.wire;
        self.detecting = None;
        if changed
            && (family.protocol != Protocol::AnyConnect
                || !matches!(self.detect, Detect::Done(Found::AnyConnect { .. })))
        {
            self.detect = Detect::Idle;
            self.group = None;
        }
        if family.protocol == Protocol::OpenVpn && self.profiles.is_empty() && !self.shows_gateway()
        {
            self.open_select = Some(from_address::MENU);
        }
        if self.is_link() {
            // practices-allow types: routing mode as stored in the tunnel fields
            if self.mode == "full" {
                self.mode = "learn";
            }
            self.look_for_machines(cx);
        }
        self.leave_guide(window, cx);
    }

    pub(super) fn search_changed(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                self.family_scroll
                    .set_offset(gpui_kit::point(px(0.), px(0.)));
                let query = input.read(cx).value();
                if !FAMILIES[self.preview_index].matches(&query)
                    && let Some(i) = FAMILIES.iter().position(|f| f.matches(&query))
                {
                    self.preview_index = i;
                    self.reveal_preview.set(true);
                }
                cx.notify();
            }
            InputEvent::PressEnter { .. } => self.apply_preview(window, cx),
            _ => {}
        }
    }

    pub(super) fn guide_key(
        &mut self,
        // practices-allow types: GPUI supplies key names as strings
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match key {
            // practices-allow types: key names come from GPUI’s Keystroke
            "escape" => self.leave_guide(window, cx),
            // practices-allow types: key names come from GPUI’s Keystroke
            "up" | "down" => {
                let query = self.query.read(cx).value();
                let mut ids = FAMILIES
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| f.matches(&query))
                    .map(|(i, _)| i);
                // practices-allow types: key names come from GPUI’s Keystroke
                let next = if key == "up" {
                    ids.rfind(|&i| i < self.preview_index)
                } else {
                    ids.find(|&i| i > self.preview_index)
                };
                if let Some(i) = next {
                    self.preview_index = i;
                    self.reveal_preview.set(true);
                    cx.notify();
                }
            }
            _ => return false,
        }
        true
    }

    pub(super) fn guide_footer(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .justify_between()
            .min_h(px(35.))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(t.muted)
                    .child("Not sure? Crake can ask the gateway."),
            )
            .child(
                quiet("detect-auto", "Detect automatically", px(30.), t)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.protocol = "auto";
                        this.leave_guide(window, cx);
                        this.gateway_changed(cx);
                    }))
                    .test_support(),
            )
    }

    fn family_list(&self, t: &Theme, cx: &mut Context<Self>) -> FamilyList {
        let query = self.query.read(cx).value();
        // Keep the preview beside a long list even on a laptop. Allow room for
        // the frame, heading, search field and the footer outside the list.
        const AROUND_LIST: f32 = 306.;
        let mut list = div()
            .id("families")
            .overflow_y_scroll()
            .track_scroll(&self.family_scroll)
            .max_h(px(self.max_height - AROUND_LIST))
            .flex()
            .flex_col()
            .gap(px(4.))
            .mt(px(8.));
        let mut row = 0;

        let mut last = None;
        for (i, f) in FAMILIES
            .iter()
            .enumerate()
            .filter(|(_, f)| f.matches(&query))
        {
            let group = match f.protocol {
                Protocol::AnyConnect | Protocol::OpenVpn => "Used with real gateways",
                Protocol::Machine => "VPN client elsewhere",
                _ => "Beta",
            };
            if last != Some(group) {
                list = list.child(
                    div()
                        .flex_none()
                        .mt(px(8.))
                        .mb(px(2.))
                        .pl(px(10.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.muted)
                        .text_size(px(13.))
                        .child(group),
                );
                last = Some(group);
                row += 1;
            }
            let selected = i == self.preview_index;
            if selected && self.reveal_preview.replace(false) {
                self.family_scroll.scroll_to_item(row);
            }
            row += 1;
            list = list.child(self.family_row(i, selected, t, cx));
        }
        FamilyList {
            list,
            empty: last.is_none(),
        }
    }
    fn family_row(
        &self,
        i: usize,
        selected: bool,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let f = &FAMILIES[i];
        let fill = if selected { t.accent_soft } else { t.panel };
        div()
            .id(f.row_id())
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .rounded(px(6.))
            .py(px(8.))
            .px(px(10.))
            .cursor_pointer()
            .text_color(if selected { t.accent } else { t.ink })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(f.name))
                    .when(!f.alias_label.is_empty(), |d| {
                        d.child(
                            div()
                                .text_color(t.muted)
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .child(f.alias_label),
                        )
                    }),
            )
            .when(selected, |d| {
                d.child(
                    svg()
                        .path("crake/chevron-right.svg")
                        .size(px(16.))
                        .text_color(t.accent),
                )
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.preview_index = i;
                this.query.update(cx, |q, cx| q.focus(window, cx));
                cx.notify();
            }))
            .feedback()
            .fill(fill, if selected { fill } else { t.surface })
            .test_support()
    }
    fn search_box(&self, t: &Theme) -> Div {
        div()
            .flex()
            .items_center()
            .h(px(40.))
            .pl(px(12.))
            .border_1()
            .border_color(t.line_strong)
            .rounded(px(6.))
            .child(
                svg()
                    .path("crake/search.svg")
                    .size(px(16.))
                    .text_color(t.muted),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&self.query).appearance(false)),
            )
    }
    pub(super) fn finder(&self, t: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let FamilyList { mut list, empty } = self.family_list(t, cx);
        let guide = div().bg(t.surface).rounded(px(8.)).p(px(20.));
        let guide = if empty {
            list = list.child(div().py(px(12.)).child(
                "No name matches. Try the app name or ask your IT team which protocol to use.",
            ));
            guide
                .child(
                    div()
                        .mt(px(8.))
                        .child("Have a gateway address? Go back to check for AnyConnect."),
                )
                .child(
                    div()
                        .flex()
                        .child(self.back_to_server("empty-back".into(), t, cx)),
                )
        } else {
            guide.child(self.preview_card(&FAMILIES[self.preview_index], t, cx))
        };
        let guide = crate::motion::turns(("guide", self.preview_index), guide, window, cx);
        div()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .min_h(px(34.))
                    .child(heading("Which VPN do you use?"))
                    .child(self.back_to_server("server-back".into(), t, cx)),
            )
            .child(
                div()
                    .mt(px(16.))
                    .flex()
                    .gap(px(GAP))
                    .items_start()
                    .child(
                        div().flex_1().min_w_0().child(self.search_box(t)).child(
                            crate::controls::over(
                                "families",
                                list.pr(px(GAP)).test_support(),
                                crate::controls::Bar::in_margin(&self.family_scroll, px(GAP)),
                                window,
                                cx,
                            )
                            .mr(px(-GAP)),
                        ),
                    )
                    .child(div().flex_1().min_w_0().child(guide)),
            )
    }

    fn back_to_server(
        &self,
        id: gpui_kit::ElementId,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        quiet(id, "Back to server", px(30.), t)
            .on_click(cx.listener(|this, _, window, cx| this.leave_guide(window, cx)))
            .test_support()
    }

    fn preview_card(&self, f: &'static Family, t: &Theme, cx: &mut Context<Self>) -> Div {
        div()
            .child(scene(f.scene, t))
            .child(
                div()
                    .mt(px(16.))
                    .text_size(px(19.))
                    .line_height(px(24.))
                    .font_weight(FontWeight::BOLD)
                    .child(f.name),
            )
            .child(div().mt(px(8.)).child(f.example_label))
            .when(beta(f.wire) && f.protocol != Protocol::Machine, |d| {
                d.child(
                    div()
                        .mt(px(8.))
                        .text_size(px(13.))
                        .text_color(t.muted)
                        .line_height(px(19.))
                        .child("Beta · Not yet tried with a real gateway."),
                )
            })
            .child(
                div()
                    .border_t_1()
                    .border_color(t.line_strong)
                    .mt(px(16.))
                    .pt(px(14.))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .child("What you’ll need"),
                    )
                    .child(div().mt(px(4.)).child(f.need_label))
                    .when_some(
                        self.authority(cx).filter(|_| f.scene == Scene::Gateway),
                        |d, a| {
                            d.child(
                                div()
                                    .mt(px(8.))
                                    .font_family(fonts::MONO)
                                    .text_size(px(13.))
                                    .truncate()
                                    .child(a),
                            )
                        },
                    ),
            )
            .child(self.apply_button(self.action_label(f), t, cx))
    }

    fn action_label(&self, f: &Family) -> &'static str {
        if f.protocol == Protocol::OpenVpn && self.profiles.is_empty() && !self.shows_gateway() {
            "Import .ovpn…"
        } else {
            f.action_label
        }
    }
    fn apply_button(&self, label: &'static str, t: &Theme, cx: &mut Context<Self>) -> Div {
        div().mt(px(16.)).flex().child(
            div()
                .id("use-protocol")
                .rounded(px(6.))
                .px(px(17.))
                .py(px(9.))
                .cursor_pointer()
                .text_color(t.accent_ink)
                .font_weight(FontWeight::SEMIBOLD)
                .child(label)
                .on_click(cx.listener(|this, _, window, cx| this.apply_preview(window, cx)))
                .feedback()
                .fill(t.accent, t.accent.blend(gpui_kit::rgba(0xffffff0f)))
                .test_support(),
        )
    }
}

fn scene(kind: Scene, t: &Theme) -> Div {
    let layer = |asset_name: &str, color| {
        svg()
            .absolute()
            .inset_0()
            .size_full()
            .path(format!("crake/setup-{asset_name}.svg"))
            .text_color(color)
    };
    div()
        .relative()
        .w_full()
        .h(px(118.))
        .child(layer("ground", t.line_strong))
        .child(layer("path", t.accent))
        .child(layer("ends", t.ink))
        .child(layer("screen", t.accent_soft))
        .when(kind != Scene::Gateway, |d| {
            d.child(layer(&format!("{}-paper", kind.asset()), t.panel))
        })
        .child(layer(kind.asset(), t.accent))
}
