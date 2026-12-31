//! Illustrations for the decision or incident beside them. Labels come
//! from current state and the recorded race; an alternate has no timer.
use super::*;
use crake_proto::line::{Direct, Race};
use gpui_kit::{Image, ImageFormat, Pixels, img};
use std::sync::Arc;

const HEIGHT: Pixels = px(148.);
const TRAVEL: Duration = Duration::from_millis(270);
const FADE: Duration = Duration::from_millis(190);
const START: f32 = 0.35;
const ALPHA_BITS: u32 = 8;
const SCALE: f32 = 352. / 340.;

fn arrows(id: impl Into<gpui_kit::ElementId>, ink: gpui_kit::Rgba, moving: bool) -> Div {
    use gpui_kit::{AnimationExt as _, Transformation, radians, svg};
    const TURN: Duration = Duration::from_millis(2800);
    let sign = svg()
        .path("crake/retry-loop.svg")
        .size(px(24.))
        .text_color(ink);
    let layer = div().absolute().size(px(24.));
    if !moving {
        return layer.child(sign);
    }
    layer.child(sign.with_animation(
        id,
        gpui_kit::Animation::new(TURN).repeat_synced(),
        |icon, phase| {
            icon.with_transformation(Transformation::rotate(radians(
                std::f32::consts::TAU * phase,
            )))
        },
    ))
}

pub(super) fn picture(source: &str, t: &Theme) -> impl IntoElement {
    let hex = |c: gpui_kit::Rgba| format!("#{:06x}", u32::from(c) >> ALPHA_BITS);
    let art = source
        .replace("currentColor", &hex(t.ink))
        .replace("var(--accent)", &hex(t.accent))
        .replace("var(--muted)", &hex(t.muted))
        .replace("var(--danger)", &hex(t.danger));
    img(Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        art.into_bytes(),
    )))
    .size_full()
}

pub(super) fn building(index: usize, t: &Theme) -> Div {
    let source = if index == 0 {
        include_str!("art/ACME.svg")
    } else {
        include_str!("art/Nordbank.svg")
    };
    div()
        .flex_none()
        .w(px(42.))
        .h(px(38.))
        .child(picture(source, t))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Kind {
    Route,
    Both,
    Test,
    Retry,
    Lock,
    Stopped,
}

impl Kind {
    pub fn mini(self, index: usize, t: &Theme, cx: &gpui_kit::App) -> Div {
        let art = match self {
            Self::Retry => include_str!("art/mini-retry.svg"),
            Self::Lock => include_str!("art/mini-lock.svg"),
            _ => include_str!("art/mini-failed.svg"),
        };
        div()
            .w(px(74.))
            .h(px(48.))
            .flex_none()
            .relative()
            .child(picture(art, t))
            .children((self == Self::Retry).then(|| {
                arrows(("retry-mini", index), t.ink, crate::motion::enabled(cx))
                    .left(px(51.))
                    .top(px(11.))
            }))
    }
    fn source(self) -> &'static str {
        match self {
            Self::Retry => include_str!("art/lost.svg"),
            Self::Lock => include_str!("art/expired.svg"),
            Self::Stopped => include_str!("art/stopped.svg"),
            Self::Route => include_str!("art/route.svg"),
            Self::Both => include_str!("art/both.svg"),
            Self::Test => include_str!("art/ask.svg"),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct DisclosureId(pub String);

pub(super) struct Paths {
    pub kind: Kind,
    pub disclosure_id: DisclosureId,
    pub upper_label: String,
    pub lower_label: String,
    pub upper_note: String,
    pub lower_note: String,
    pub endpoint_label: String,
}

fn direct(race: Option<Race>) -> &'static str {
    match race.map(|r| r.direct) {
        Some(Direct::NoAnswer { .. }) => "No reply",
        Some(Direct::Refused) => "Refused",
        Some(Direct::Unreachable) => "Unreachable",
        None => "Not in use",
    }
}
impl Paths {
    pub fn route(d: &Decision, model: &Model, alternate_label: Option<String>) -> Self {
        let display = model.display_of(d.entry.tunnel.as_deref());
        let race = d.entry.race;
        let timed = |text: String| {
            race.map_or_else(
                || text.clone(),
                |r| format!("{text} · {} ms", r.through.as_millis()),
            )
        };
        let disclosure_id = DisclosureId(format!(
            "route:{}:{}",
            d.entry.ts,
            alternate_label.is_some()
        ));
        let endpoint_label = d
            .entry
            .message
            .strip_prefix("Sent ")
            .and_then(|s| s.split_once('.'))
            .map(|(label, _)| label)
            .filter(|s| s.chars().all(char::is_alphabetic))
            .and_then(|s| {
                let mut chars = s.chars();
                Some(format!(
                    "{}{}",
                    chars.next()?.to_uppercase(),
                    chars.as_str()
                ))
            })
            .unwrap_or_else(|| "Host".into());
        if let Some(other) = alternate_label {
            return Self {
                kind: Kind::Both,
                disclosure_id,
                upper_label: timed(display),
                lower_label: other,
                upper_note: "In use".into(),
                lower_note: "Also answers".into(),
                endpoint_label,
            };
        }
        let test = d.action == Some(Action::Send);
        Self {
            kind: if test { Kind::Test } else { Kind::Route },
            disclosure_id,
            upper_label: "Direct".into(),
            lower_label: format!("Through {display}"),
            upper_note: direct(race).into(),
            lower_note: timed(if test { "Test only" } else { "In use" }.into()),
            endpoint_label,
        }
    }

    pub fn controls(
        self,
        index: usize,
        t: &Theme,
        cx: &mut Context<Panel>,
    ) -> (impl IntoElement + use<>, impl IntoElement + use<>) {
        let disclosure_id = self.disclosure_id.clone();
        let id = gpui_kit::ElementId::Name(format!("disclosure-{}", disclosure_id.0).into());
        let fault = matches!(self.kind, Kind::Retry | Kind::Stopped | Kind::Lock);
        let control = Disclosure {
            disclosure_id,
            index,
            fault,
            theme: *t,
            panel: cx.entity(),
        };
        (
            control,
            Drawing {
                id,
                index,
                paths: self,
                theme: *t,
                panel: cx.entity(),
            },
        )
    }
}

#[derive(gpui_kit::IntoElement)]
struct Disclosure {
    disclosure_id: DisclosureId,
    index: usize,
    fault: bool,
    theme: Theme,
    panel: Entity<Panel>,
}

impl gpui_kit::RenderOnce for Disclosure {
    fn render(self, _: &mut Window, cx: &mut gpui_kit::App) -> impl IntoElement {
        let t = self.theme;
        let open = self.panel.read(cx).expanded.contains(&self.disclosure_id);
        let label = match (open, self.fault) {
            (true, true) => "Hide impact",
            (false, true) => "What’s affected?",
            (true, false) => "Hide paths",
            (false, false) => "Show paths",
        };
        div()
            .id(("paths", self.index))
            .keys()
            .cursor_pointer()
            .text_size(px(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .underline()
            .active(|s| s.text_color(t.accent))
            .feedback()
            .ink(t.muted, t.ink)
            .child(label)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                self.panel.update(cx, |p, cx| {
                    if !p.expanded.remove(&self.disclosure_id) {
                        p.expanded.insert(self.disclosure_id.clone());
                    }
                    cx.notify();
                });
            })
            .test_support()
    }
}

#[derive(gpui_kit::IntoElement)]
struct Drawing {
    id: gpui_kit::ElementId,
    index: usize,
    paths: Paths,
    theme: Theme,
    panel: Entity<Panel>,
}
#[derive(Default)]
struct Animation {
    height: Option<crate::log_view::Tween>,
    start: Option<Instant>,
}

impl gpui_kit::RenderOnce for Drawing {
    fn render(self, window: &mut Window, cx: &mut gpui_kit::App) -> impl IntoElement {
        let open = self
            .panel
            .read(cx)
            .expanded
            .contains(&self.paths.disclosure_id);
        let state = window.use_keyed_state(self.id, cx, |_, _| Animation::default());
        let moving = crate::motion::enabled(cx);
        let (phase, elapsed) = state.update(cx, |a, _| {
            let phase = crate::log_view::fold_phase(&mut a.height, open, window, moving);
            let elapsed = if moving && (open || phase > 0.) {
                a.start.get_or_insert_with(Instant::now).elapsed()
            } else {
                a.start = None;
                TRAVEL
            };
            (phase, elapsed)
        });
        if !open && phase == 0. {
            return div();
        }
        if elapsed < TRAVEL {
            window.request_animation_frame()
        }
        let progress = |duration: Duration| elapsed.as_secs_f32() / duration.as_secs_f32();
        let fade = START + (1. - START) * crate::log_view::curve(progress(FADE));
        let x = px(230.) - px(118.) * (1. - crate::log_view::curve(progress(TRAVEL)));
        div()
            .h(HEIGHT * phase)
            .overflow_hidden()
            .flex()
            .justify_center()
            .child(
                div()
                    .id(("impact", self.index))
                    .mt(px(12.))
                    .w(px(352.))
                    .h(px(132.))
                    .relative()
                    .opacity(fade)
                    .child(self.paths.draw(x, &self.theme, self.index, moving))
                    .test_support(),
            )
    }
}

fn label(text: String, ink: gpui_kit::Rgba, top: Pixels) -> Div {
    div()
        .absolute()
        .top(top)
        .left(px(78.))
        .w(px(190.))
        .truncate()
        .text_center()
        .text_size(px(15.))
        .line_height(px(18.))
        .text_color(ink)
        .child(text)
}
impl Paths {
    fn draw(self, x: Pixels, t: &Theme, index: usize, moving: bool) -> Div {
        let fault = matches!(self.kind, Kind::Lock | Kind::Retry | Kind::Stopped);
        let top = self.kind == Kind::Both;
        let chosen = if top { t.accent } else { t.ink };
        let lower = if top || self.kind == Kind::Test {
            t.ink
        } else {
            t.accent
        };
        let endpoint = label(self.endpoint_label, t.ink, px(96.))
            .left(px(269.))
            .w(px(82.));
        let upper = if fault { px(-2.) } else { px(3.) };
        let note = if fault { px(45.) } else { px(37.) };
        let mut scene = div()
            .size_full()
            .relative()
            .font_weight(FontWeight::SEMIBOLD)
            .child(picture(self.kind.source(), t))
            .children((self.kind == Kind::Retry).then(|| {
                arrows(("retry-scene", index), t.ink, moving)
                    .left(px(163.))
                    .top(px(19.))
            }))
            .child(label("You".into(), t.ink, px(96.)).left_0().w(px(64.)))
            .child(label(self.upper_label, chosen, upper))
            .child(
                label(self.upper_note, t.muted, note)
                    .font_weight(FontWeight::NORMAL)
                    .text_size(px(14.)),
            )
            .child(label(self.lower_label, lower, px(70.)))
            .child(
                label(self.lower_note, t.muted, px(105.))
                    .font_weight(FontWeight::NORMAL)
                    .text_size(px(14.)),
            );
        if !fault {
            scene = scene.child(endpoint)
        }
        if matches!(self.kind, Kind::Route | Kind::Both) {
            let y = if top { px(30.) } else { px(94.) };
            scene = scene.child(
                div()
                    .absolute()
                    .left(x * SCALE - px(4.5))
                    .top(y * SCALE - px(4.5))
                    .size(px(9.))
                    .rounded_full()
                    .bg(t.accent),
            );
        }
        scene
    }
}
