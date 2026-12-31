//! The parts sign-in's cards share.

use super::*;
use crake_proto::link::page::Page;

pub(super) const HOVER_TIME: Duration = Duration::from_millis(160);

pub(super) fn title(text: String) -> Div {
    div()
        .text_size(px(20.))
        .line_height(px(26.))
        .font_weight(FontWeight::BOLD)
        .child(text)
}

pub(super) fn para(text: String, color: gpui_kit::Rgba) -> Div {
    div()
        .mt(px(8.))
        .line_height(px(20.))
        .text_color(color)
        .child(crate::said::said(&text))
}

/// What a gateway's field is called in Crake's sentence: "ACME asks for
/// your group". A name not in the table gets none, and the title keeps the
/// gateway's word (design/proposals/audit-2026-10-17.html, 8).
pub(super) fn asks_for(label: &str) -> Option<&'static str> {
    let l = label.trim().trim_end_matches(':').to_ascii_lowercase();
    Some(match l.as_str() {
        "group" => "your group",
        "username" | "user name" | "user" | "login" => "your username",
        "password" => "your password",
        "passcode" | "otp" | "token" | "code" | "one-time password" | "one-time code"
        | "verification code" => "a code",
        "second password" | "secondary password" | "password 2" => "your second password",
        "pin" => "your PIN",
        _ => return None,
    })
}

pub(super) fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_lowercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

/// Reached the gateway, signed in, tunnel up: done (a plain check, ink:
/// a confirmation, not a decision of Crake's), now
/// (dots, semibold), later (muted, no mark); or failed there (a red cross).
/// The gateway's name is a machine fact: mono.
/// `signing`: the sign-in step's words while it's under way ("Waiting for
/// you in Firefox"), "Signing in" otherwise.
pub(super) fn steps(
    at: usize,
    failed: Option<(usize, String)>,
    signing: Option<Div>,
    spec: &Spec,
    t: &Theme,
) -> Div {
    let failed_row = failed.as_ref().map(|(_, row)| row.clone());
    let failed = failed.map(|(at, _)| at);
    // A container's: the container, as people name it ("acme-vpn").
    let reached = crake_proto::link::machine(&spec.gateway).map_or(spec.gateway.clone(), |m| m.0);
    let gateway = gpui_kit::SharedString::from(crate::theme::breakable(&reached));
    // A container's client was asked (another-machine-sign-in.html):
    // Crake never sees its gateway.
    // practices-allow types: the protocol's name as craked's API carries it
    let reached_word = if spec.protocol == "link" {
        "Asked the client in"
    } else {
        "Reached"
    };
    let rows = [
        (
            named(reached_word, gateway.clone()),
            named("Reaching", gateway),
        ),
        (
            div().child("Signed in"),
            signing.unwrap_or_else(|| div().child("Signing in")),
        ),
        (
            div().child("Tunnel up"),
            div().child("Bringing the tunnel up"),
        ),
    ];
    let mut list = said(t);
    for (i, (done, doing)) in rows.into_iter().enumerate() {
        if failed.is_some_and(|f| i > f) {
            break;
        }
        let (mark, text, bold, color) = if failed == Some(i) {
            (
                Some(checks::Mark::Failed),
                div().child(failed_row.clone().unwrap_or_default()),
                true,
                t.danger,
            )
        } else if i < at {
            (Some(checks::Mark::Done), done, false, t.ink)
        } else if i == at {
            // Under way: ink (DESIGN.md, Colour: teal is for decisions).
            (Some(checks::Mark::UnderWay), doing, true, t.ink)
        } else {
            (None, done, false, t.muted)
        };
        list = list.child(
            said_row(mark, color)
                .when(bold, |r| r.font_weight(FontWeight::SEMIBOLD))
                .child(step_words(i, i <= at, text, t)),
        );
    }
    list
}

/// A step's words: muted until the sign-in reaches it.
fn step_words(i: usize, reached: bool, text: Div, t: &Theme) -> impl IntoElement + use<> {
    let inks = crate::motion::Inks {
        off: t.muted,
        on: t.ink,
    };
    crate::motion::inked(("step", i), reached, inks, text.flex_1().min_w_0())
}

/// "Waiting for you in Firefox", and on a line of its own the page's
/// host, for an https page (design/proposals/sign-in-page-host.html,
/// B, chosen with E and D on 2026-12-05).
pub(super) fn waiting(browser_words: &str, page: Option<&Page>) -> Div {
    div()
        .child(format!("Waiting for you in {browser_words}"))
        .children(page.map(Page::host).map(|host| {
            div()
                .flex()
                .flex_wrap()
                .items_baseline()
                .gap_x(px(4.))
                .font_weight(FontWeight::NORMAL)
                .child("on")
                .child(
                    div()
                        .id("page-host")
                        .min_w_0()
                        .font_family(fonts::MONO)
                        .text_size(px(13.))
                        .child(crate::theme::breakable(host))
                        .test_support(),
                )
        }))
}

/// "Reaching vpn.acme.example"; a name too long for the row goes under its
/// word.
fn named(word: &'static str, gateway: gpui_kit::SharedString) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap_x(px(4.))
        .child(word)
        .child(
            div()
                .id("step-gateway")
                .font_weight(FontWeight::NORMAL)
                .min_w_0()
                .font_family(fonts::MONO)
                .text_size(px(13.))
                .child(gateway)
                .test_support(),
        )
}

/// The tinted block of what happened so far (tone, not outlines).
pub(super) fn said(t: &Theme) -> Div {
    div()
        .mt(px(16.))
        .py(px(4.))
        .px(px(12.))
        .rounded(px(8.))
        .bg(t.surface)
}

/// One of its rows: the mark's column (empty for a step not reached yet).
pub(super) fn said_row(mark: Option<checks::Mark>, color: gpui_kit::Rgba) -> Div {
    // The mark on the row's first line: a row of two lines (a host under
    // its words) keeps it beside the words, not between the lines.
    div().flex().items_start().gap(px(10.)).py(px(8.)).child(
        div()
            .w(px(16.))
            .h(px(20.))
            .flex()
            .items_center()
            .flex_none()
            .children(mark.map(|m| {
                if m == checks::Mark::UnderWay {
                    Waiting(color).into_any_element()
                } else {
                    svg()
                        .path(if m == checks::Mark::Done {
                            "crake/signin-check.svg"
                        } else {
                            "crake/signin-cross.svg"
                        })
                        .size(px(16.))
                        .text_color(color)
                        .into_any_element()
                }
            })),
    )
}

#[derive(gpui_kit::IntoElement)]
struct Waiting(gpui_kit::Rgba);

impl gpui_kit::RenderOnce for Waiting {
    fn render(self, window: &mut Window, cx: &mut gpui_kit::App) -> impl IntoElement {
        const PERIOD: f32 = 1.2;
        const OFFSET: f32 = 0.2;
        const MIN: f32 = 0.3;
        let start = window.use_keyed_state("waiting-dots", cx, |_, _| std::time::Instant::now());
        let moving = crate::motion::enabled(cx);
        let elapsed = start.read(cx).elapsed().as_secs_f32();
        if moving {
            window.request_animation_frame();
        }
        div().flex().gap(px(2.)).children((0..=2).map(|i| {
            let p = ((elapsed - i as f32 * OFFSET).max(0.) / PERIOD).fract();
            let alpha = if moving {
                MIN + (1. - MIN) * super::scene::ease(2. * p.min(1. - p))
            } else {
                1.
            };
            div().size(px(4.)).rounded_full().bg(self.0).opacity(alpha)
        }))
    }
}

fn bright(mut color: gpui_kit::Rgba, brightness_factor: f32) -> gpui_kit::Rgba {
    let by = brightness_factor;
    color.r *= by;
    color.g *= by;
    color.b *= by;
    color
}

/// The card's buttons: the main action first, the way out last.
pub(super) fn buttons() -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .mt(px(16.))
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Look {
    /// Teal, the action that moves on.
    Primary,
    /// A quiet box: everything else.
    Quiet,
    Opening,
    Disabled,
}

pub(super) fn button(
    id: impl Into<gpui_kit::ElementId>,
    label: &'static str,
    look: Look,
    t: &Theme,
) -> crate::motion::Hover {
    use crate::motion::HoverExt as _;
    const HOVER: f32 = 1.09;
    const PRESSED: f32 = 0.93;
    div()
        .id(id)
        .feedback()
        .timed(HOVER_TIME)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .whitespace_nowrap()
        .h(px(34.))
        .px(px(12.))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .border_1()
        .when(matches!(look, Look::Primary | Look::Quiet), |b| {
            b.cursor_pointer()
        })
        .when(look == Look::Opening, |b| {
            b.cursor_default().border_color(t.line).text_color(t.ink)
        })
        .when(look == Look::Disabled, |b| {
            b.border_color(t.line).bg(t.surface).text_color(t.muted)
        })
        .when(look == Look::Primary, |b| {
            b.border_color(t.accent)
                .fill(t.accent, bright(t.accent, HOVER))
                .edge(t.accent, bright(t.accent, HOVER))
                .text_color(t.accent_ink)
        })
        // practices-allow pop: a button keeps the look it was made with
        .when(look == Look::Quiet, |b| {
            b.border_color(t.line)
                .bg(t.panel)
                .text_color(t.ink)
                .fill(t.panel, t.accent_soft)
                .active(|s| {
                    s.bg(bright(t.accent_soft, PRESSED))
                        .border_color(bright(t.line, PRESSED))
                        .text_color(bright(t.ink, PRESSED))
                })
        })
        .child(label)
        .on_mouse_down(gpui_kit::MouseButton::Left, keep_press)
}

/// A press on a control is its own: the card's window drag doesn't take it.
pub(super) fn keep_press(
    _: &gpui_kit::MouseDownEvent,
    _: &mut gpui_kit::Window,
    cx: &mut gpui_kit::App,
) {
    cx.stop_propagation();
}

pub(super) fn checkbox(
    id: &'static str,
    on: bool,
    label: &'static str,
    t: &Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(13.))
        .cursor_default()
        .child(check_mark(on, t))
        .child(label)
        .on_mouse_down(gpui_kit::MouseButton::Left, keep_press)
}

fn check_mark(on: bool, t: &Theme) -> impl IntoElement + use<> {
    use crate::motion::HoverExt as _;
    // F1 uses Chromium's native control colours for an empty box and
    // its check. Keep the shared animated fill and the user's accent.
    let edge = if t.dark {
        gpui_kit::rgb(0x858585)
    } else {
        gpui_kit::rgb(0x767676)
    };
    let paper = if t.dark {
        gpui_kit::rgb(0x3b3b3b)
    } else {
        t.panel
    };
    let pointed = if t.dark {
        gpui_kit::rgb(0xacacac)
    } else {
        gpui_kit::rgb(0x4f4f4f)
    };
    div()
        .id("check-edge")
        .feedback()
        .timed(HOVER_TIME)
        .fill(edge, pointed)
        .relative()
        .size(px(16.))
        .flex_none()
        .rounded(px(2.))
        .child(div().absolute().inset(px(1.)).rounded(px(1.)).bg(paper))
        .child(crate::controls::tick_box(
            on,
            div()
                .absolute()
                .inset_0()
                .size(px(16.))
                .flex_none()
                .rounded(px(2.))
                .flex()
                .items_center()
                .justify_center(),
            svg()
                .path("crake/signin-tick.svg")
                .size(px(14.))
                .text_color(paper),
            t,
        ))
}
