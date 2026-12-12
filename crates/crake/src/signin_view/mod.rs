//! The sign-in window (design/screens/sign-in.html): the steps as they
//! happen, the gateway's questions in its own words, and what went wrong
//! when it couldn't connect.

use std::time::Duration;

/// How long "Copied" shows after Copy for helpdesk.
const COPIED_FOR: Duration = Duration::from_secs(3);

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, Div, Entity, FontWeight, Stateful, Subscription, TestSupportExt, Window, div, px, svg,
};

use crate::Request;
use crate::model::Model;
use crate::signin::{Ask, Event, Prompt, Reply, Spec};
use crate::theme::{Theme, fonts};

#[cfg(unix)]
mod asks;
mod checks;
mod client;
mod code;
mod explain;
mod failed;
#[cfg(unix)]
mod page;
mod question;
mod up;
mod widgets;
#[cfg(unix)]
mod words;
// Against a fake openconnect, a shell script.
#[cfg(all(test, unix))]
mod tests;

/// "Connected" shows this long before the window closes.
const CONNECTED_SHOWN: Duration = Duration::from_millis(900);

use self::explain::explain;
use self::widgets::{
    Look, button, buttons, checkbox, keep_press, lower_first, para, said, said_row, steps, title,
    waiting,
};
use crate::focus::Keys as _;

pub const WIDTH: f32 = 340.;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Stage {
    Reaching,
    SigningIn,
    /// OpenVPN: finishing on the page opened in the browser (its address,
    /// and the browser's name).
    Browser {
        url: String,
        browser: String,
    },
    Asking(Prompt),
    /// Signed in; waiting for craked to bring the tunnel up.
    Connecting,
    Up,
    /// It stopped at this step (see `steps`), for this reason.
    Failed {
        reason: String,
        at: usize,
    },
}

impl Stage {
    /// Which card it is: one taking another's place fades in. The steps
    /// are one card as they go on.
    fn place(&self) -> &'static str {
        match self {
            Stage::Reaching | Stage::SigningIn | Stage::Connecting | Stage::Up => "steps",
            Stage::Browser { .. } => "browser",
            Stage::Asking(_) => "asking",
            Stage::Failed { .. } => "failed",
        }
    }

    /// The step it's at: reaching the gateway, signing in, tunnel up.
    fn step(&self) -> usize {
        match self {
            Stage::Reaching => 0,
            Stage::SigningIn | Stage::Browser { .. } | Stage::Asking(_) => 1,
            Stage::Connecting => 2,
            Stage::Up => 3, // literal: the fourth of the steps shown
            Stage::Failed { at, .. } => *at,
        }
    }
}

pub struct SignIn {
    spec: Spec,
    requests: async_channel::Sender<Request>,
    replies: async_channel::Sender<Reply>,
    stage: Stage,
    field: Entity<InputState>,
    /// A code of six digits, a box for each (`code`).
    code: Entity<gpui_kit::base::OtpState>,
    /// The window's own focus, for Esc.
    focus: gpui_kit::FocusHandle,
    /// The trust question's "Don't connect", where the keyboard starts when
    /// the gateway's certificate changed.
    dont_connect: gpui_kit::FocusHandle,
    /// The password shows while it's typed ("Show").
    shown: bool,
    remember: bool,
    keep_certificate: bool,
    model: Entity<Model>,
    /// The session went to the app or craked: closing ends nothing.
    handed_over: bool,
    /// Copy for helpdesk was used, and when ("Copied" shows for a while).
    copied: Option<std::time::Instant>,
    /// When it began to reach the gateway (this try).
    reaching_since: std::time::Instant,
    /// Why the gateway couldn't be reached, as checked (`checks`).
    checks: Option<checks::Checks>,
    /// A container's client's last words, when its command ended badly.
    // practices-allow types: the client's own words, shown as it said them
    client_said: Option<String>,
    /// A container's client: the lines before the last answer are shown
    /// (`words`), until the next question. Unix only, as the relay is:
    /// Windows' clippy found these three never read (CI, 2026-12-06).
    #[cfg(unix)]
    earlier: bool,
    /// Where the client's words are scrolled: to their end at each question.
    #[cfg(unix)]
    words_scroll: gpui_kit::ScrollHandle,
    /// Whether the box's top faded, as last painted (lines scrolled away).
    #[cfg(unix)]
    faded: std::rc::Rc<std::cell::Cell<bool>>,
    /// A question Crake asks in its own words, typed yourself instead
    /// (`asks`), until the next question.
    #[cfg(unix)]
    typed: bool,
    /// A yes-or-no question's default answer, where the keyboard starts.
    #[cfg(unix)]
    default_answer: gpui_kit::FocusHandle,
    _subscriptions: Vec<Subscription>,
}

/// Asks the app to close the window.
pub struct Close;

impl gpui_kit::EventEmitter<Close> for SignIn {}

/// Runs a sign-in and feeds its events to the view.
fn start(
    spec: Spec,
    requests: async_channel::Sender<Request>,
    window: &mut Window,
    cx: &mut Context<SignIn>,
) -> async_channel::Sender<Reply> {
    let (events, incoming) = async_channel::unbounded();
    // OpenVPN 3 profiles run as openvpn3 sessions; OpenVPN's and IPsec's
    // sign-in is craked's questions; the rest is openconnect.
    let replies = match spec.protocol.as_str() {
        "openvpn3" => {
            crate::ovpn3::start(spec.tunnel.clone(), spec.gateway.clone(), events, requests)
        }
        // A container's client, its command run here (`link::relay`).
        // practices-allow types: the protocol's name as craked's API carries it
        "link" => client::relayed(&spec, events, cx),
        p if crate::signin::craked_asks(p) => {
            let asks = cx.default_global::<crate::openvpn::Asks>();
            crate::openvpn::start(spec.tunnel.clone(), events, requests, asks)
        }
        _ => crate::signin::start(spec, events),
    };
    cx.spawn_in(window, async move |this, cx| {
        while let Ok(event) = incoming.recv().await {
            if this
                .update_in(cx, |this, window, cx| this.on_event(event, window, cx))
                .is_err()
            {
                return;
            }
        }
    })
    .detach();
    replies
}

impl Render for SignIn {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let card_scroll = crate::controls::scroll_handle("sign-in-card", window, cx);
        let room = room(window, cx);
        let t = Theme::current(cx);
        let display = self.spec.display.clone();
        // What the card holds, all of it, however much of it shows: the
        // window is measured from it (`fit_window`).
        let held = div().flex().flex_col();
        let place = self.stage.place();
        let held = match self.stage.clone() {
            Stage::Asking(prompt) => held.child(self.question(&prompt, &t, window, cx)),
            // "When it can't connect" (failed.rs).
            Stage::Failed { reason, at } => held.child(self.failed(&reason, at, &t, cx)),
            // design/screens/sign-in.html, "Single sign-on".
            Stage::Browser { url, browser } => held
                .child(title(format!("Sign in to {display}")))
                .child(para(
                    "Finish in the browser tab Crake opened. This window updates by itself.".into(),
                    t.ink,
                ))
                .child(steps(
                    1,
                    None,
                    Some(waiting(
                        &browser,
                        crake_proto::link::page::Page::read(&url).ok().as_ref(),
                    )),
                    &self.spec,
                    &t,
                ))
                .child(
                    buttons()
                        .child(
                            button("open-again", "Open the page again", Look::Quiet, &t)
                                .keys()
                                .on_click(move |_, _, cx| cx.open_url(&url))
                                .test_support(),
                        )
                        .child(
                            button("cancel", "Don\u{2019}t connect", Look::Quiet, &t)
                                .keys()
                                .on_click(cx.listener(|this, _, _, cx| this.cancel(cx)))
                                .test_support(),
                        ),
                ),
            stage => held
                .child(title(format!("Sign in to {display}")))
                .child(para("This window updates by itself.".into(), t.ink))
                .child(steps(stage.step(), None, None, &self.spec, &t))
                .child(
                    buttons().child(
                        button("cancel", "Don\u{2019}t connect", Look::Quiet, &t)
                            .keys()
                            .on_click(cx.listener(|this, _, _, cx| this.cancel(cx)))
                            .test_support(),
                    ),
                ),
        };
        let card = div()
            .relative()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .child(crate::motion::turns(place, held, window, cx));
        // No title bar: the card moves by dragging it anywhere but its
        // controls; Esc closes it too.
        div()
            .id("sign-in")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .on_key_down(crate::focus::tab_moves)
            .on_key_down(cx.listener(|this, event: &gpui_kit::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" || crate::focus::closes_window(event) {
                    this.cancel(cx);
                }
            }))
            .on_mouse_down(gpui_kit::MouseButton::Left, |_, window, _| {
                window.start_window_move()
            })
            .child(crate::controls::over(
                "card",
                // Never past its screen's bottom: a gateway's long list of
                // groups, or a long error, scrolls inside the card instead
                // (Cancel and Try again had gone below a 768 px screen,
                // 2026-10-19).
                // The card of sign-in.html: 12 px corners, a hairline, 22 px
                // inside.
                div()
                    .id("sign-in-card")
                    .relative()
                    .w(px(WIDTH))
                    .flex()
                    .flex_col()
                    .pt(px(CARD_TOP))
                    .px(px(22.))
                    .pb(px(CARD_BOTTOM))
                    .bg(t.panel)
                    .map(|card| crate::chrome::card_edge(card, t.line))
                    .text_color(t.ink)
                    .font_family(fonts::UI)
                    .text_size(px(14.))
                    .line_height(px(20.))
                    .max_h(px(room))
                    .overflow_y_scroll()
                    .track_scroll(&card_scroll)
                    .child(card.child(fit_window(room)))
                    .test_support(),
                &card_scroll,
                window,
                cx,
            ))
    }
}

/// Least room below the window's top, and what's kept clear above the
/// screen's bottom edge (a bottom bar's place).
const ROOM_LEAST: f32 = 240.;
const SCREEN_BOTTOM: f32 = 56.;

/// What's kept clear above a Mac screen's visible bottom (the Dock is
/// already outside it).
#[cfg(target_os = "macos")]
const MAC_SCREEN_BOTTOM: f32 = 16.;

/// The card's tallest: from where the window is down to its screen's bottom.
fn room(window: &Window, cx: &gpui_kit::App) -> f32 {
    let top = f32::from(window.bounds().origin.y);
    // macOS: GPUI measures a window from the top of the screen it's on,
    // not from the main one's, so the main screen's height gave a window
    // on a taller second screen too little room and its card scrolled
    // (2026-10-26). That screen's visible part, menu bar and Dock left out.
    #[cfg(target_os = "macos")]
    if let Some(display) = window.display(cx) {
        let visible = display.visible_bounds();
        let bottom = f32::from(visible.origin.y + visible.size.height);
        return (bottom - top - MAC_SCREEN_BOTTOM).max(ROOM_LEAST);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = cx;
    crate::place::monitors()
        .first()
        .map_or_else(crate::place::max_window_height, |m| {
            (m.y + m.h - top - SCREEN_BOTTOM).max(ROOM_LEAST)
        })
}

/// The card's padding above and below what it holds.
const CARD_TOP: f32 = 22.;
const CARD_BOTTOM: f32 = 22.;

/// The window follows the card's height (it grows and shrinks downward),
/// measured from what the card holds, which never shrinks to the window.
fn fit_window(room: f32) -> impl IntoElement {
    gpui_kit::canvas(
        move |bounds, window, _| {
            let height = wanted_height(f32::from(bounds.size.height), room);
            let want = gpui_kit::size(px(WIDTH), px(height));
            let have = window.viewport_size();
            if (f32::from(have.height) - f32::from(want.height)).abs() > crate::windows::FIT_SLACK {
                window.on_next_frame(move |window, _| window.resize(want));
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// The window's height for a card holding `content` that tall: all of it
/// with the card's padding, up to `room`, and the card's hairlines
/// (`chrome::CARD_BORDERS`). The card itself shrinks to the window, so its
/// own height was the window's, not what it needs (a window that opened
/// short only crept up and stopped short on a Mac, Cancel cut in half,
/// 2026-10-26); and what GPUI says it could scroll counted the padding
/// once more, as the card's measuring canvas spans it: 38 points too
/// tall, an empty band under the card (a Mac, 0.15.4, 2026-10-27).
pub(crate) fn wanted_height(content: f32, room: f32) -> f32 {
    (content + CARD_TOP + CARD_BOTTOM).min(room) + crate::chrome::CARD_BORDERS
}

impl SignIn {
    /// Where sign-in is (journey tests).
    #[cfg(test)]
    pub(crate) fn stage(&self) -> &Stage {
        &self.stage
    }

    /// Whose sign-in it is (the journeys, Linux's and Windows').
    #[cfg(all(test, any(target_os = "linux", windows)))]
    pub(crate) fn tunnel(&self) -> &str {
        &self.spec.tunnel
    }

    pub fn new(
        spec: Spec,
        model: Entity<Model>,
        requests: async_channel::Sender<Request>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = cx.new(|cx| InputState::new(window, cx).masked(true));
        let code = cx.new(|cx| gpui_kit::base::OtpState::new(code::DIGITS, window, cx));
        let replies = start(spec.clone(), requests.clone(), window, cx);
        // Connecting, as far as the tray and panel go, from now on; until
        // this window goes, unless the session was handed over first.
        let tunnel = spec.tunnel.clone();
        model.update(cx, |m, cx| {
            m.signing_in(&tunnel, true, false);
            cx.notify();
        });
        cx.on_release(|this: &mut Self, cx| this.ended(cx)).detach();
        let subscriptions = vec![
            cx.subscribe_in(&field, window, |this, _, event: &InputEvent, _, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.answer(cx);
                }
            }),
            // The tunnel coming up (or not) after sign-in (`up`).
            cx.observe(&model, |this, model, cx| this.tunnel_changed(&model, cx)),
            cx.observe_window_appearance(window, |_, _, cx| {
                Theme::current(cx).sync_components(cx);
                cx.notify();
            }),
        ];
        Self {
            spec,
            model,
            handed_over: false,
            copied: None,
            reaching_since: std::time::Instant::now(),
            checks: None,
            client_said: None,
            #[cfg(unix)]
            earlier: false,
            #[cfg(unix)]
            words_scroll: gpui_kit::ScrollHandle::new(),
            #[cfg(unix)]
            faded: std::rc::Rc::default(),
            #[cfg(unix)]
            typed: false,
            #[cfg(unix)]
            default_answer: cx.focus_handle(),
            requests,
            replies,
            stage: Stage::Reaching,
            field,
            code,
            focus: cx.focus_handle(),
            dont_connect: cx.focus_handle(),
            shown: false,
            remember: true,
            keep_certificate: true,
            _subscriptions: subscriptions,
        }
    }

    fn on_event(&mut self, event: Event, window: &mut Window, cx: &mut Context<Self>) {
        // Up, the window is going: a client that holds its VPN goes on
        // talking (`up`), and nothing it says asks anything any more.
        if self.stage == Stage::Up {
            return;
        }
        match event {
            Event::Reached => self.stage = Stage::SigningIn,
            Event::Browser(url) => {
                self.stage = Stage::Browser {
                    url,
                    browser: crate::sys::browser_name(),
                };
            }
            #[cfg(unix)]
            Event::Page { page, container } => self.page(page, container, window, cx),
            Event::Prompt(prompt) => {
                let secret = client::secret(&prompt.ask);
                #[cfg(unix)]
                {
                    self.earlier = false;
                    self.typed = false;
                    self.to_the_end(cx);
                }
                self.field.update(cx, |f, cx| {
                    f.set_value("", window, cx);
                    f.set_masked(secret, window, cx);
                });
                // A certificate that changed since it was trusted: the
                // keyboard starts on "Don't connect", for a second look.
                if matches!(
                    prompt.ask,
                    Ask::TrustServer {
                        trusted_on: Some(_),
                        ..
                    }
                ) {
                    window.focus(&self.dont_connect, cx);
                } else if code::six_digits(&prompt) {
                    self.code.update(cx, |c, cx| {
                        c.set_value("", window, cx);
                        c.focus(window, cx);
                    });
                } else {
                    // A question Crake asks in its own words starts on
                    // its answers (`asks`).
                    #[cfg(unix)]
                    let answers = self.focus_asked(&prompt.ask, window, cx);
                    #[cfg(not(unix))]
                    let answers = false;
                    if !answers {
                        self.field.update(cx, |f, cx| f.focus(window, cx));
                    }
                }
                self.shown = false;
                self.stage = Stage::Asking(prompt);
            }
            Event::Done(session) => {
                self.stage = Stage::Connecting;
                self.handed_over = true;
                self.signing(false, true, cx);
                // Let in only as AnyConnect: remembered, and said openly.
                if let Some(ua) = &session.user_agent
                    && self.spec.user_agent.as_ref() != Some(ua)
                {
                    let _ = self
                        .requests
                        .send_blocking(Request::ActsAs(self.spec.gateway.clone(), ua.clone()));
                }
                let _ = self.requests.send_blocking(Request::ConnectWithSession(
                    self.spec.tunnel.clone(),
                    session,
                ));
            }
            Event::Attached(path, fields) => {
                self.handed_over = true;
                // (Still "signing in" until the app has the session: then
                // nothing else takes it over meanwhile.)
                // The session stays the app's; its control goes with it.
                let _ = self.requests.send_blocking(Request::Attach(
                    self.spec.tunnel.clone(),
                    path,
                    fields,
                    self.replies.clone(),
                ));
                return cx.emit(Close);
            }
            // A container's command finished well: its VPN brings the
            // tunnel up (the model's "connected").
            #[cfg(unix)]
            Event::Ran => self.stage = Stage::Connecting,
            // Failed, in the client's own words (and the helpdesk's copy
            // with the command's end too).
            #[cfg(unix)]
            Event::ClientEnded { container, said } => {
                let reason = format!(
                    "The command in {} ended. The client said: \u{201c}{said}\u{201d}",
                    container.0
                );
                self.client_said = Some(said);
                return self.on_event(Event::Failed(reason), window, cx);
            }
            Event::Failed(reason) => {
                if reason == "Cancelled." {
                    return cx.emit(Close);
                }
                self.signing(false, false, cx);
                let at = self.stage.step().min(2);
                // A gateway that didn't answer: check why (openconnect's;
                // craked reaches OpenVPN's and IPsec's itself).
                if explain(&reason, at, &self.spec).unreachable
                    && self.spec.program() == "openconnect"
                {
                    self.check_why(self.reaching_since, cx);
                }
                self.stage = Stage::Failed { reason, at };
                window.focus(&self.focus, cx);
            }
        }
        cx.notify();
    }

    fn answer(&mut self, cx: &mut Context<Self>) {
        let boxes = matches!(&self.stage, Stage::Asking(p) if code::six_digits(p));
        let text = if boxes {
            self.code.read(cx).value().to_string()
        } else {
            self.field.read(cx).value().to_string()
        };
        self.reply(text, cx);
    }

    fn reply(&mut self, text: String, cx: &mut Context<Self>) {
        // "Trust it" on openconnect's question: remembered for this gateway
        // (`signin::trust`); craked keeps IPsec's and OpenVPN's itself.
        if let Stage::Asking(prompt) = &self.stage
            && let Ask::TrustServer {
                fingerprint: Some(pin),
                ..
            } = &prompt.ask
            && text == "yes"
            && self.spec.program() == "openconnect"
        {
            let trusted = crate::prefs::Trusted {
                pin: pin.clone(),
                on: jiff::Zoned::now().date().to_string(),
            };
            self.spec.trusted = Some(trusted.clone());
            let gateway = self.spec.gateway.clone();
            cx.update_global::<crate::prefs::Prefs, _>(|prefs, _| {
                prefs.trusted.insert(gateway, trusted);
                prefs.save();
            });
        }
        let _ = self.replies.send_blocking(Reply::Answer {
            text,
            remember: self.remember,
            keep_certificate: self.keep_certificate,
        });
        self.stage = Stage::SigningIn;
        cx.notify();
    }

    fn signing(&self, on: bool, handed_over: bool, cx: &mut Context<Self>) {
        let tunnel = self.spec.tunnel.clone();
        self.model.update(cx, |m, cx| {
            m.signing_in(&tunnel, on, handed_over);
            cx.notify();
        });
    }

    fn retry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.handed_over = false;
        self.signing(true, false, cx);
        self.replies = start(self.spec.clone(), self.requests.clone(), window, cx);
        self.stage = Stage::Reaching;
        self.reaching_since = std::time::Instant::now();
        self.checks = None;
        self.client_said = None;
        // OpenVPN, IPsec: craked runs the sign-in; switched on again, it
        // asks.
        if crate::signin::craked_asks(&self.spec.protocol) {
            let _ = self
                .requests
                .send_blocking(Request::Switch(self.spec.tunnel.clone(), true));
        }
        cx.notify();
    }

    /// What happened, in plain text for whoever helps.
    fn copy_for_helpdesk(&mut self, cx: &mut Context<Self>) {
        let reason = match &self.stage {
            Stage::Failed { reason, .. } => reason.clone(),
            _ => return,
        };
        let now = jiff::Zoned::now().strftime("%Y-%m-%d %H:%M %Z").to_string();
        let mut text = format!(
            "Crake, {now}\nCouldn\u{2019}t sign in to {} ({}, {}).\n{reason}\n",
            self.spec.display, self.spec.gateway, self.spec.protocol
        );
        if let Some(checks) = &self.checks {
            text += &format!("Checked:\n{}", checks.as_text(&self.spec.gateway));
        }
        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text));
        // Said, then gone: it copied (it used to copy and say nothing).
        self.copied = Some(std::time::Instant::now());
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED_FOR).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        let _ = self.replies.send_blocking(Reply::Cancel);
        // A container's: its helper runs already, and goes too.
        // practices-allow types: the protocol's name as craked's API carries it
        if self.spec.protocol == "link" {
            let _ = self
                .requests
                .send_blocking(Request::Switch(self.spec.tunnel.clone(), false));
        }
        // Not connecting from now on, whenever the view itself goes
        // (whoever still holds it: the journey kept Globex "connecting").
        self.ended(cx);
        cx.emit(Close);
    }

    /// The window's sign-in is over: the tunnel no longer shows as
    /// connecting, unless its session was handed over.
    fn ended(&self, cx: &mut gpui_kit::App) {
        if self.handed_over {
            return;
        }
        let tunnel = self.spec.tunnel.clone();
        self.model.update(cx, |m, cx| {
            if m.signing_in.contains(&tunnel) {
                m.signing_in(&tunnel, false, false);
                cx.notify();
            }
        });
    }

    /// The tunnel's Edit, where its key or certificate is changed; this
    /// window goes.
    fn change_key(&mut self, cx: &mut Context<Self>) {
        let _ = self
            .requests
            .send_blocking(Request::NewTunnel(Some(self.spec.tunnel.clone())));
        self.cancel(cx);
    }
}
