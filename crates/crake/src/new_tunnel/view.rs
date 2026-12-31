//! New tunnel's window: the frame, the steps bar, the body and Continue.

use super::*;
use gpui_kit::AnimationExt as _;

impl NewTunnel {
    /// The steps as tabs: a done one wears the check in place of its
    /// number, the current one its underline.
    pub(super) fn steps(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let mut bar = div()
            .flex()
            .border_b_1()
            .border_color(t.line)
            .gap(px(24.))
            .mx(px(24.));
        for (i, label) in ["Server", "Sign-in", "Routing"].into_iter().enumerate() {
            let n = i + 1;
            let (selected, done) = (self.step == n, self.step > n);
            let sign = if done {
                svg()
                    .path("crake/check.svg")
                    .size(px(14.))
                    .text_color(t.ink)
                    .into_any_element()
            } else {
                div()
                    .font_family(fonts::MONO)
                    .font_weight(FontWeight::NORMAL)
                    .text_size(px(13.))
                    .text_color(t.muted)
                    .child(n.to_string())
                    .into_any_element()
            };
            bar = bar.child(
                div()
                    .id(("step", i))
                    .py(px(12.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .border_b_2()
                    .border_color(if selected {
                        t.accent
                    } else {
                        gpui_kit::transparent_black().into()
                    })
                    .text_color(if selected || done { t.ink } else { t.muted })
                    .font_weight(if done {
                        FontWeight::NORMAL
                    } else {
                        FontWeight::SEMIBOLD
                    })
                    .child(sign)
                    .child(label)
                    .when(done, |d| {
                        d.cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.step = n;
                                this.problem = None;
                                cx.notify();
                            }))
                    }),
            );
        }
        bar
    }

    /// Header: the title, the way out, close. With macOS's own window
    /// buttons (top left; `chrome`): the title after them, no close of
    /// Crake's.
    fn header(&self, t: &Theme, title: String, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let system = crate::chrome::system_buttons(cx);
        // The way out names what stays.
        let way_out = if self.editing.is_some() {
            "Don\u{2019}t save"
        } else {
            "Don\u{2019}t add it"
        };
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(10.))
            .min_h(px(55.))
            .pl(crate::chrome::header_left(cx, px(20.)))
            .pr(px(16.))
            .when(system, crate::chrome::on_buttons_line)
            .border_b_1()
            .border_color(t.line)
            .on_mouse_down(gpui_kit::MouseButton::Left, |_, window, _| {
                window.start_window_move()
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(17.))
                    .line_height(px(24.))
                    .font_weight(FontWeight::BOLD)
                    .child(title),
            )
            .child(
                quiet("cancel", way_out, px(34.), t)
                    .on_mouse_down(gpui_kit::MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation()
                    })
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Close)))
                    .test_support(),
            )
            .when(!system, |header| {
                header.child(
                    crate::chrome::close_button(t)
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(Close)))
                        .test_support(),
                )
            })
    }
}

impl Render for NewTunnel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let new_tunnel_body_scroll = crate::controls::scroll_handle("new-tunnel-body", window, cx);
        if self.demo_to_end && self.machines.vm.is_done() {
            self.demo_to_end = false;
            new_tunnel_body_scroll.scroll_to_bottom();
        }
        // A name taken from an imported .ovpn (`import`): set here, where
        // there's the window.
        if let Some(name) = self.pending_name.take() {
            self.name.update(cx, |f, cx| f.set_value(name, window, cx));
        }
        let t = Theme::current(cx);
        let title = match &self.editing {
            Some(name) => format!("Edit {}", self.model.read(cx).display_of(Some(name))),
            None => "New tunnel".to_owned(),
        };
        let body: AnyElement = match self.step {
            1 if self.protocols_open => self.finder(&t, window, cx).into_any_element(),
            1 => self.server(&t, cx).into_any_element(),
            2 if self.is_link() => {
                let pages = self.opened_pages(&t, cx);
                self.machine_sign_in(pages, &t).into_any_element()
            }
            2 => self.sign_in(&t, cx).into_any_element(),
            _ => self.routing(&t, cx).into_any_element(),
        };
        let browsing = self.protocols_open;
        let disabled = self.protocol().is_none() && !self.from_address.shown;
        let body = crate::motion::turns(
            ("step", if browsing { 0 } else { self.step }),
            body,
            window,
            cx,
        );
        let next_label = match (self.step, &self.editing) {
            (LAST_STEP, Some(_)) => "Save",
            (LAST_STEP, None) => "Add and connect",
            _ => "Continue",
        };
        let max_height = self.max_height;
        // The window is the card: as tall as this step needs.
        let fit = gpui_kit::canvas(
            move |bounds, window, cx| {
                // Measured inside the card's 1 px border: add it back, or
                // each resize comes out 2 px short.
                let want =
                    (f32::from(bounds.size.height) + crate::chrome::CARD_BORDERS).min(max_height);
                if (f32::from(window.viewport_size().height) - want).abs()
                    > crate::windows::FIT_SLACK
                {
                    window.defer(cx, move |window, _| {
                        window.resize(gpui_kit::size(px(WIDTH), px(want)));
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let (surface, accent, muted, ink) = (t.surface, t.accent, t.muted, t.accent_ink);
        let card = div()
            .id("new-tunnel")
            .track_focus(&self.focus)
            .relative()
            .w_full()
            // Its own height, never squeezed to the window's: the canvas
            // below measures it, and the window grows to it.
            .flex_none()
            .flex()
            .flex_col()
            .bg(t.panel)
            .map(|card| crate::chrome::card_edge(card, t.line))
            .overflow_hidden()
            .text_color(t.ink)
            .font_family(fonts::UI)
            .text_size(px(14.))
            .line_height(px(20.))
            .on_key_down(cx.listener(|this, e: &gpui_kit::KeyDownEvent, window, cx| {
                // Tab moves between the step's fields here, and only here:
                // the app's windows have no Root binding it (a test
                // window's has, so the key stops at this card).
                if this.protocols_open && this.guide_key(&e.keystroke.key, window, cx) {
                    cx.stop_propagation();
                }
                // practices-allow types: key names come from GPUI’s Keystroke
                else if e.keystroke.key == "tab" {
                    this.tab(e.keystroke.modifiers.shift, window, cx);
                    cx.stop_propagation();
                } else if crate::focus::closes_window(e) {
                    cx.emit(Close);
                } else if e.keystroke.key == "escape" {
                    if this.open_select.is_some() {
                        this.open_select = None;
                        cx.notify();
                    } else {
                        cx.emit(Close);
                    }
                }
            }))
            .child(self.header(&t, title, cx))
            .child(self.steps(&t, cx))
            .child(crate::controls::over(
                "new-tunnel-body",
                div()
                    .id("body")
                    // Its natural height; scrolls only past the screen's
                    // (less the header, steps and footer).
                    .flex_none()
                    .max_h(px(max_height - 190.))
                    .overflow_y_scroll()
                    .pt(px(20.))
                    .px(px(24.))
                    .pb(px(24.))
                    .child(body)
                    .when_some(self.problem.clone(), |b, p| {
                        b.child(
                            div()
                                .mt(px(14.))
                                .text_size(px(13.))
                                .text_color(t.danger)
                                .child(p),
                        )
                    })
                    .track_scroll(&new_tunnel_body_scroll)
                    .test_support(),
                crate::controls::Bar::in_margin(&new_tunnel_body_scroll, px(24.)),
                window,
                cx,
            ))
            // Keep the guide separate from step navigation.
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .py(px(12.))
                    .px(px(20.))
                    // What scrolls passes under it (critique-2026-10-15, 3).
                    .border_t_1()
                    .border_color(t.line)
                    .when(browsing, |d| {
                        d.child(div().flex_1().child(self.guide_footer(&t, cx)))
                    })
                    .when(!browsing, |d| {
                        d.child(crate::motion::comes(
                            "back-comes",
                            self.step > 1,
                            quiet("back", "Back", px(36.), &t)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    // Pressed again as it fades: step 1 is the first.
                                    this.step = (this.step - 1).max(1);
                                    this.problem = None;
                                    cx.notify();
                                }))
                                .test_support(),
                        ))
                        .child(div().flex_1())
                        .child(
                            div()
                                .id("next")
                                .when(!disabled, |d| d.cursor_pointer())
                                .child(
                                    div()
                                        .h(px(38.))
                                        .px(px(17.))
                                        .flex()
                                        .items_center()
                                        .rounded(px(6.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(next_label)
                                        .with_spring(
                                            "continue-ready",
                                            crate::motion::toward(!disabled),
                                            move |button, phase| {
                                                button
                                                    .bg(phase.interpolate(surface, accent))
                                                    .text_color(phase.interpolate(muted, ink))
                                            },
                                        ),
                                )
                                .when(!disabled, |d| {
                                    d.on_click(cx.listener(|this, _, _, cx| this.next(cx)))
                                })
                                .test_support(),
                        )
                    }),
            )
            .child(fit);
        div().w_full().flex().flex_col().child(card)
    }
}
