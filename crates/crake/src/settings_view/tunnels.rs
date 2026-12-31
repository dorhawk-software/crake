//! Settings, Tunnels: the tunnels in the order traffic tries them, drag to
//! reorder, edit, remove, open detail.

use super::*;

/// An element id's number for a tunnel not in the try order.
const UNPLACED: usize = 99;
/// A row's grip and its number: their columns.
const GRIP: f32 = 16.;
const NUMBER: f32 = 10.;
const ROW_GAP: Pixels = px(8.);
const REORDER: std::time::Duration = std::time::Duration::from_millis(230);
enum Direction {
    Up,
    Down,
}

fn connection(tunnel: &crate::client::Tunnel, muted: gpui_kit::Rgba) -> Div {
    let words = crate::model::tunnel_state(tunnel);
    let (status, extra) = words.split_once(" · ").unwrap_or((&words, ""));
    div()
        .min_w(px(64.))
        .max_w(px(152.))
        .text_right()
        .text_size(px(13.))
        .line_height(px(19.))
        .child(status.to_owned())
        .when(!extra.is_empty(), |d| {
            d.child(div().text_color(muted).child(extra.to_owned()))
        })
}

impl Settings {
    fn row_motion(&self, cx: &gpui_kit::App) -> Option<std::time::Duration> {
        (crate::motion::enabled(cx) && self.removing.is_none()).then_some(REORDER)
    }

    fn arrow(&self, index: usize, key_name: &str, cx: &mut Context<Self>) {
        let dest = if matches!(key_name, "up") {
            Direction::Up
        } else if matches!(key_name, "down") {
            Direction::Down
        } else {
            return;
        };
        cx.stop_propagation();
        self.move_profile(index, dest, cx);
    }
    /// Settings → Tunnels (design/proposals/settings-tunnels.html): every
    /// tunnel in the order Crake tries them, then the full tunnels that take
    /// everything else; Edit and Remove… for those added here.
    pub(super) fn tunnels(
        &self,
        model: &Model,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tried: Vec<crate::client::Tunnel> = model.try_order().into_iter().cloned().collect();
        let full: Vec<crate::client::Tunnel> = model
            .tunnels
            .iter()
            .filter(|x| x.full_tunnel)
            .cloned()
            .collect();
        let names: Vec<String> = tried.iter().map(|x| x.name.clone()).collect();
        let mut list = group().mt(px(16.)).flex().flex_col().gap(ROW_GAP);
        let mut top = px(0.);
        if tried.is_empty() && full.is_empty() {
            list = list.child(
                div()
                    .py(px(16.))
                    .text_color(t.muted)
                    .child("No tunnels yet. Choose New tunnel to add one."),
            );
        }
        for (i, tunnel) in tried.iter().enumerate() {
            let names = names.clone();
            let hover = t.accent_soft;
            let key = gpui_kit::ElementId::Name(format!("row-offset-{}", tunnel.name).into());
            let state = window.use_keyed_state(key, cx, |_, _| {
                (None, std::rc::Rc::new(std::cell::Cell::new(px(90.))))
            });
            let (dy, height) = state.update(cx, |(tween, height), cx| {
                let duration = self.row_motion(cx);
                (
                    crate::log_view::travel(tween, top, window, duration) - top,
                    height.clone(),
                )
            });
            top += height.get() + ROW_GAP;
            if let Some(question) = self.confirm_remove(tunnel, Some(i), t, cx) {
                list = list.child(question);
                continue;
            }
            list = list.child(
                div()
                    .flex_none()
                    .on_children_prepainted(move |rows, _, _| height.set(rows[0].size.height))
                    .child(
                        self.tunnel_row(tunnel, Some(i), t, cx)
                            .relative()
                            .top(dy)
                            .flex_none()
                            .on_drag(
                                Dragged {
                                    from: i,
                                    label: tunnel.display.clone(),
                                    t: *t,
                                },
                                |d, _, _, cx| cx.new(|_| d.clone()),
                            )
                            .drag_over::<Dragged>(move |s, _, _, _| s.bg(hover))
                            .on_drop(cx.listener(move |this, d: &Dragged, _, _| {
                                let mut names = names.clone();
                                let moved = names.remove(d.from);
                                names.insert(i, moved);
                                this.set("order", names.join("\n"));
                            }))
                            .feedback()
                            .timed(learning::HOVER)
                            .fill(t.panel, t.nav_hover),
                    ),
            );
        }
        if !full.is_empty() {
            list = list.child(
                div()
                    .pt(px(14.))
                    .when(!tried.is_empty(), |d| d.border_t_1().border_color(t.line))
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.muted)
                    .child("Everything else goes through:"),
            );
            for tunnel in &full {
                list = match self.confirm_remove(tunnel, None, t, cx) {
                    Some(question) => list.child(question),
                    None => list.child(self.tunnel_row(tunnel, None, t, cx)),
                };
            }
        }
        div()
            .child(
                div()
                    .mt(px(20.))
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex_1()
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .line_height(px(22.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Try tunnels in this order"),
                            )
                            .when(tried.len() > 1, |d| {
                                d.child(sub(
                                    if tried.len() == 2 {
                                        "Drag a grip or press it to swap positions."
                                    } else {
                                        "Drag a grip or press it to move a tunnel."
                                    },
                                    t,
                                ))
                            }),
                    )
                    .child(
                        div()
                            .id("new-tunnel")
                            .text_size(px(13.))
                            .h(px(34.))
                            .px(px(12.))
                            .flex()
                            .items_center()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(t.line_strong)
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .active(|s| s.bg(t.accent_soft).border_color(t.accent))
                            .feedback()
                            .ink(t.ink, t.accent)
                            .child("New tunnel")
                            .keys()
                            .on_click(cx.listener(|this, _, _, _| {
                                this.requests.send_blocking(Request::NewTunnel(None)).ok();
                            }))
                            .test_support(),
                    ),
            )
            .child(list)
            .when(!tried.is_empty(), |d| {
                d.child(
                    div()
                        .mt(px(16.))
                        .border_t_1()
                        .border_color(t.line)
                        .pt(px(20.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .child(
                                    div()
                                        .flex_1()
                                        .child(
                                            div()
                                                .text_size(px(15.))
                                                .line_height(px(22.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child("When two tunnels answer"),
                                        )
                                        .child(sub("This choice also appears in Learning.", t)),
                                )
                                .child(self.both_picker(model, t, cx)),
                        )
                        .child(
                            self.available(t, cx)
                                .opacity(self.transitions.fade(Titled::TwoAnswer)),
                        ),
                )
            })
    }

    /// One tunnel: grip and number (when it's tried in order), name, state,
    /// gateway and protocol, who may change it, and its switch
    /// (design/proposals/settings-tunnels-switch.html).
    pub(super) fn tunnel_row(
        &self,
        tunnel: &crate::client::Tunnel,
        position: Option<usize>,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let protocol = crate::tunnel_detail::protocol_name(&tunnel.protocol).to_owned();
        // A tunnel through another machine shows the machine where others
        // show their gateway (through-a-machine.html).
        let gateway =
            crate::model::machine::machine(tunnel).map_or_else(|| tunnel.gateway.clone(), |m| m.0);
        let on = matches!(tunnel.state.as_str(), "connected" | "connecting");
        let right = self.row_actions(tunnel, position, t, cx);
        div()
            .id(gpui_kit::ElementId::Name(format!("tunnel-{}", tunnel.name).into()))
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(12.)).px(px(12.)).rounded(px(8.))
            .child(match position {
                Some(0) if self.model.read(cx).try_order().len()==1=>div().w(px(36.)).text_center().text_color(t.muted).child("1").into_any_element(),
                Some(i) => div().id(("move-tunnel",i)).w(px(36.)).h(px(40.)).flex_none().flex().gap(px(8.)).items_center().justify_center().keys().cursor_grab()
                    .rounded(px(6.)).active(|s|s.bg(t.accent_soft).cursor_grabbing())
                    .on_key_down(cx.listener(move|this,event:&gpui_kit::KeyDownEvent,_,cx|{
                        this.arrow(i,&event.keystroke.key,cx);
                    }))
                    .child(div().w(px(12.)).h(px(20.)).child(examples::picture(include_str!("art/grip.svg"),t)))
                    .child(div().font_family(fonts::MONO).text_size(px(13.)).text_color(t.muted).child((i+1).to_string()))
                    .on_click(cx.listener(move|this,_,_,cx|{
                        this.move_profile(i,if i==0{Direction::Down}else{Direction::Up},cx);
                    })).test_support()
                    .into_any_element(),
                None => div().w(px(36.)).flex_none().into_any_element(),
            })
            .child(
                // Its name and gateway open tunnel detail.
                div()
                    .id(gpui_kit::ElementId::Name(format!("open-{}", tunnel.name).into()))
                    .flex_1()
                    .min_w_0()
                    .cursor_pointer()
                    .flex().items_center().gap(px(12.)).rounded(px(6.))
                    .active(|s|s.bg(t.accent_soft))
                    .keys()
                    .child(div().w(px(92.)).h(px(61.)).flex_none().child(examples::picture(if tunnel.managed{include_str!("art/ACME.svg")}else{include_str!("art/Nordbank.svg")},t)))
                    .child(div().flex_1().min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .min_w_0().truncate().text_size(px(16.)).line_height(px(22.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(tunnel.display.clone()),
                            )
                            .when(tunnel.managed, |d| {
                                d.child(
                                    div()
                                        .flex_none().flex().items_center().gap(px(6.)).text_size(px(13.)).font_weight(FontWeight::SEMIBOLD)
                                        .child(svg().path("crake/section-managed.svg").size(px(16.)).text_color(t.ink))
                                        .child("Managed by IT"),
                                )
                            })
                            .when(crate::new_tunnel::beta(&tunnel.protocol), |d| {
                                d.child(crate::new_tunnel::beta_tag(t))
                            })
                            ,
                    )
                    .child(
                        div()
                            .mt(px(4.))
                            .truncate()
                            .font_family(fonts::MONO)
                            .text_size(px(13.))
                            .text_color(t.muted)
                            .child(gateway),
                    )
                    .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(t.muted).child(protocol))
                    .when(position.is_none(), |d| {
                        d.child(sub(
                            "A full tunnel: while it\u{2019}s on, whatever the tunnels above don\u{2019}t take goes through it.",
                            t,
                        ))
                    })
                    // Why it can't be switched on now (it clashes with one
                    // that's up).
                    .when(!on && !tunnel.clash.is_empty(), |d| {
                        d.child(sub(&tunnel.clash, t))
                    }))
                    .on_click({
                        let name = tunnel.name.clone();
                        cx.listener(move |this, _, _, _| {
                            this.requests.send_blocking(Request::OpenDetail(name.clone(), None)).ok();
                        })
                    }).test_support(),
            )
            .child(right)
            // Opens tunnel detail too: says the row leads somewhere.
            .child(
                div()
                    .id(gpui_kit::ElementId::Name(format!("chevron-{}", tunnel.name).into()))
                    .size(px(28.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .feedback().fill(t.panel,t.surface)
                    .child(
                        svg()
                            .path("crake/chevron-right.svg")
                            .size(px(18.))
                            .text_color(t.ink),
                    )
                    .on_mouse_down(gpui_kit::MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation()
                    })
                    .keys()
                    .on_click({
                        let name = tunnel.name.clone();
                        cx.listener(move |this, _, _, _| {
                            this.requests
                                .send_blocking(Request::OpenDetail(name.clone(), None))
                                .ok();
                        })
                    }).test_support(),
            )
            .child(connection(tunnel, t.muted))
            .child(widgets::switch(gpui_kit::ElementId::Name(format!("switch-{}", tunnel.name).into()),on,t).ml(px(4.))
                .on_mouse_down(gpui_kit::MouseButton::Left, |_, _, cx|cx.stop_propagation())
                .keys()
                .on_click({
                    let name = tunnel.name.clone();
                    cx.listener(move |this, _, _, _| {
                        this.requests.send_blocking(Request::Switch(name.clone(), !on)).ok();
                    })
                }).test_support())
    }

    fn move_profile(&self, index: usize, direction: Direction, cx: &Context<Self>) {
        let mut names: Vec<_> = self
            .model
            .read(cx)
            .try_order()
            .iter()
            .map(|t| t.name.clone())
            .collect();
        let to = match direction {
            Direction::Up => index.saturating_sub(1),
            Direction::Down => index + 1,
        };
        if index != to && index.max(to) < names.len() {
            names.swap(index, to);
            self.set("order", names.join("\n"));
        }
    }

    /// Who may change a tunnel: Edit and Remove… for one added here, who
    /// set it up for the rest.
    fn row_actions(
        &self,
        tunnel: &crate::client::Tunnel,
        position: Option<usize>,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match tunnel.source.as_str() {
            "app" => {
                let (edit, remove) = (tunnel.name.clone(), tunnel.name.clone());
                div()
                    .flex()
                    .gap(px(8.))
                    .flex_none()
                    .child(
                        small_button(
                            ("edit", position.unwrap_or(UNPLACED)),
                            "Edit",
                            t.ink,
                            None,
                            t,
                        )
                        .keys()
                        .on_click(cx.listener(move |this, _, _, _| {
                            this.requests
                                .send_blocking(Request::NewTunnel(Some(edit.clone())))
                                .ok();
                        }))
                        .test_support(),
                    )
                    .child(
                        // Red only when it's armed: pointed at, or in the
                        // confirm step (design/proposals/audit-2026-10-17.html, 2).
                        small_button(
                            ("remove", position.unwrap_or(UNPLACED)),
                            "Remove\u{2026}",
                            t.ink,
                            Some(t.danger),
                            t,
                        )
                        .keys()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.removing = Some(remove.clone());
                            cx.notify();
                        }))
                        .test_support(),
                    )
                    .into_any_element()
            }
            "managed" => div()
                .max_w(px(144.))
                .truncate()
                .text_size(px(13.))
                .text_color(t.muted)
                .child(format!("Set up by {}", tunnel.organisation))
                .into_any_element(),
            _ => div()
                .flex_none()
                .text_size(px(13.))
                .text_color(t.muted)
                .child("From the config file")
                .into_any_element(),
        }
    }

    /// "Remove Home lab?" in its row's place, after Remove… was pressed.
    pub(super) fn confirm_remove(
        &self,
        tunnel: &crate::client::Tunnel,
        position: Option<usize>,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        (self.removing.as_deref() == Some(tunnel.name.as_str())).then(|| {
            let name = tunnel.name.clone();
            asked(t)
                .flex()
                .gap(px(12.))
                .child(div().w(px(GRIP)).flex_none())
                .child(
                    div()
                        .w(px(NUMBER))
                        .flex_none()
                        .font_family(fonts::MONO)
                        .text_size(px(13.))
                        .text_color(t.muted)
                        .child(position.map(|i| (i + 1).to_string()).unwrap_or_default()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!("Remove {}?", tunnel.display)),
                        )
                        .child(sub(
                            "What Crake learned for it and its saved sign-in go too.",
                            t,
                        ))
                        .child(
                            div()
                                .mt(px(12.))
                                .flex()
                                .gap(px(8.))
                                .child(
                                    small_button("keep-tunnel", "Keep it", t.ink, None, t)
                                        .keys()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.removing = None;
                                            cx.notify();
                                        }))
                                        .test_support(),
                                )
                                .child(
                                    small_button("remove-tunnel", "Remove", t.danger, None, t)
                                        .keys()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.requests
                                                .send_blocking(Request::RemoveTunnel(name.clone()))
                                                .ok();
                                            this.removing = None;
                                            cx.notify();
                                        }))
                                        .test_support(),
                                ),
                        ),
                )
        })
    }
}
