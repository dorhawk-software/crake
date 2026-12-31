//! Illustrations use fictional sites only. Example switches never send a request.
use super::preview::{Availability, Policy, Preview, Site};
use super::*;
use gpui_kit::{Image, ImageFormat, img};
use std::sync::Arc;
use std::time::Duration;

pub(super) fn picture(source: &str, t: &Theme) -> impl IntoElement {
    let hex = |color: gpui_kit::Rgba| format!("#{:06x}", u32::from(color) >> ALPHA_BITS);
    let svg = source
        .replace("currentColor", &hex(t.ink))
        .replace("var(--ink)", &hex(t.ink))
        .replace("var(--edge)", &hex(t.line_strong))
        .replace("var(--soft)", &hex(t.surface))
        .replace("var(--wash)", &hex(t.accent_soft))
        .replace("var(--accent)", &hex(t.accent))
        .replace("var(--muted)", &hex(t.muted))
        .replace("var(--paper)", &hex(t.panel));
    img(Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        svg.into_bytes(),
    )))
    .size_full()
}
const ALPHA_BITS: u32 = 8;
impl Settings {
    /// Under "When two tunnels answer" in Tunnels: what the tunnels that are
    /// on would do.
    pub(super) fn available(&self, t: &Theme, cx: &Context<Self>) -> Div {
        let plan = self.preview(cx);
        match plan.on {
            Availability::Both => self.both(plan, t, cx),
            Availability::Neither => div().child(
                div()
                    .id("no-example-route")
                    .mt(px(12.))
                    .p(px(16.))
                    .rounded(px(8.))
                    .bg(t.surface)
                    .child("No tunnels are on. A site that needs a tunnel won’t open.")
                    .test_support(),
            ),
            Availability::Only(one) => only(plan, one, self.transitions.dot(Titled::TwoAnswer), t),
        }
    }

    fn preview(&self, cx: &Context<Self>) -> Preview {
        Preview::new(self.model.read(cx), self.seen_with(cx).both)
    }

    fn both(&self, plan: Preview, t: &Theme, cx: &Context<Self>) -> Div {
        let winner = plan.winner();
        let source = if winner == plan.first {
            include_str!("art/first.svg")
        } else {
            include_str!("art/second.svg")
        };
        let sites = [plan.first, plan.first.other()];
        let captions = sites.map(|site| {
            format!(
                "{} · {}",
                site.reply(),
                plan.policy.outcome_text(site == winner)
            )
        });
        let lanes = [0, 1].map(|i| Lane {
            name: sites[i].label(),
            caption: &captions[i],
            selected: sites[i] == winner,
        });
        let end = Destination {
            label: "The host",
            dot: self.transitions.dot(Titled::TwoAnswer),
        };
        let first = plan.first.label();
        let title = if plan.policy == Policy::Ask {
            format!("{first} would carry it until you choose.")
        } else {
            format!("{} would carry it.", winner.label())
        };
        sample(
            self.example_head(Titled::TwoAnswer, t, cx),
            routes(source, end, &lanes, t),
            copy(
                title,
                format!(
                    "Say both tunnels reach files.acme.internal. {}",
                    choice_said(plan)
                ),
            )
            .when(plan.many, |d| {
                d.child(note("Your first two available tunnels.", t.muted))
            }),
            t.surface,
        )
    }
}

fn choice_said(plan: Preview) -> String {
    let first = plan.first.label();
    match plan.policy {
        Policy::Ask => format!(
            "Crake would start with {first}. The panel and a notification would offer Use {}.",
            plan.first.other().label()
        ),
        Policy::Faster => {
            "Nordbank would reply 23 ms sooner. The order wouldn’t matter.".to_owned()
        }
        Policy::First => {
            format!("{first} comes first in your list. Reply times wouldn’t matter.")
        }
    }
}

fn only(plan: Preview, one: Site, dot: Pixels, t: &Theme) -> Div {
    let source = if plan.single {
        include_str!("art/only.svg")
    } else if plan.first == one {
        include_str!("art/only-first.svg")
    } else {
        include_str!("art/only-second.svg")
    };
    let lanes = [plan.first, plan.first.other()].map(|site| Lane {
        name: site.label(),
        caption: if site == one { "Answers" } else { "Off" },
        selected: site == one,
    });
    let shown = if plan.single { &lanes[..1] } else { &lanes };
    let name = one.label();
    let why = if plan.single {
        format!("{name} is your only tunnel.")
    } else if plan.many {
        format!("The other tunnels are off, so Crake would try {name}.")
    } else {
        format!("The other tunnel is off, so Crake would try {name}.")
    };
    let end = Destination {
        label: "The host",
        dot,
    };
    sample(
        head(),
        routes(source, end, shown, t),
        copy(
            format!("Only {name} could carry it."),
            format!("Say files.acme.internal needs a tunnel. {why}"),
        ),
        t.surface,
    )
}

fn recipients(provider: Lane, company: Lane, site: Site, t: &Theme) -> Div {
    let mut art = div().flex().gap(px(12.));
    for (lane, source) in [
        (
            provider,
            if provider.selected {
                include_str!("art/provider-chosen.svg")
            } else {
                include_str!("art/provider-off.svg")
            },
        ),
        (
            company,
            match (site, company.selected) {
                (Site::Acme, true) => include_str!("art/ACME-chosen.svg"),
                (Site::Acme, false) => include_str!("art/ACME-off.svg"),
                (Site::Bank, true) => include_str!("art/Nordbank-chosen.svg"),
                (Site::Bank, false) => include_str!("art/Nordbank-off.svg"),
            },
        ),
    ] {
        art = art.child(
            div()
                .w(px(168.))
                .text_center()
                .child(
                    div()
                        .mx(px(9.))
                        .w(px(150.))
                        .h(px(73.))
                        .mb(px(4.))
                        .child(picture(source, t)),
                )
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.ink)
                        .child(lane.name.to_owned()),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .line_height(px(19.))
                        .text_color(t.ink)
                        .child(lane.caption.to_owned()),
                ),
        );
    }
    art
}
fn unknown(head: Div, ask: bool, site: Site, t: &Theme) -> Div {
    let first = site.label();
    let art = recipients(
        Lane {
            name: "Provider DNS",
            caption: "Sees the name first",
            selected: true,
        },
        Lane {
            name: &format!("{first} DNS"),
            caption: if ask {
                "Sees the name next"
            } else {
                "Not asked"
            },
            selected: ask,
        },
        site,
        t,
    );
    let (title, end) = if ask {
        (
            format!("{first} would get the name too."),
            format!("Crake would ask {first} next and find the address."),
        )
    } else {
        (
            "Only your provider would see the name.".to_owned(),
            "Crake would stop there, so the site wouldn’t open.".to_owned(),
        )
    };
    sample(
        head,
        art,
        copy(
            title,
            format!(
                "builds.example isn’t on the internal list. Say your provider doesn’t know it. {end}"
            ),
        ),
        t.surface,
    )
}

fn sharing(head: Div, hide: bool, t: &Theme) -> Div {
    let (source, host) = if hide {
        (include_str!("art/hidden.svg"), "[host]")
    } else {
        (include_str!("art/visible.svg"), "git.acme.internal")
    };
    let art = div().w(px(260.)).h(px(100.)).child(picture(source, t));
    let words = div()
        .id("sharing-example")
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child("A line in Copy for helpdesk"),
        )
        .child(
            div()
                .my(px(4.))
                .font_family(fonts::MONO)
                .text_size(px(13.))
                .child(format!("13:21 · {host} through ACME · 38 ms")),
        )
        .child(note(
            "Nothing is sent. You paste it where you choose.",
            t.muted,
        ))
        .test_support();
    sample(head, art, div().child(words), t.surface)
}

/// "Example", first of all: what follows isn't happening.
pub(super) fn head() -> Div {
    div()
        .mb(px(12.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(16.))
        .gap_y(px(8.))
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child("Example"),
        )
}

fn sample(head: Div, art: Div, words: Div, surface: gpui_kit::Rgba) -> Div {
    div()
        .mt(px(16.))
        .py(px(16.))
        .px(px(20.))
        .bg(surface)
        .rounded(px(8.))
        .child(head)
        .child(
            div()
                .min_h(px(100.))
                .flex()
                .items_center()
                .gap(px(24.))
                .child(art.flex_none())
                .child(words.flex_1().min_w_0()),
        )
}
fn copy(title: impl Into<String>, body: impl AsRef<str>) -> Div {
    let title = title.into();
    div()
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .id(gpui_kit::ElementId::Name(title.clone().into()))
                .child(title)
                .test_support(),
        )
        .child(
            div()
                .my(px(4.))
                .child(crate::said::said(body.as_ref()).small_hosts()),
        )
}
pub(super) fn note(text: impl IntoElement, colour: gpui_kit::Rgba) -> Div {
    div()
        .text_size(px(13.))
        .line_height(px(19.))
        .text_color(colour)
        .child(text)
}

#[derive(Clone, Copy)]
struct Lane<'a> {
    name: &'a str,
    caption: &'a str,
    selected: bool,
}

struct Destination {
    label: &'static str,
    dot: Pixels,
}
fn routes(source: &'static str, end: Destination, lanes: &[Lane], t: &Theme) -> Div {
    let label = |text: &str, selected: bool| {
        div()
            .text_center()
            .font_weight(if selected {
                FontWeight::BOLD
            } else {
                FontWeight::SEMIBOLD
            })
            .text_color(t.ink)
            .child(text.to_owned())
    };
    let mut art = div()
        .relative()
        .w(px(348.))
        .h(px(141.))
        .child(picture(source, t))
        .child(
            label("You", false)
                .absolute()
                .left_0()
                .top(px(110.))
                .w(px(68.)),
        )
        .child(
            label(end.label, false)
                .absolute()
                .right(px(-5.))
                .top(px(110.))
                .w(px(92.)),
        );
    for (i, lane) in lanes.iter().enumerate() {
        art = art.child(
            div()
                .absolute()
                .left(px(85.))
                .w(px(162.))
                .top([px(13.), px(87.)][i])
                .child(label(lane.name, lane.selected))
                .child(
                    label(lane.caption, lane.selected)
                        .mt(px(10.))
                        .when(!lane.selected, |d| d.font_weight(FontWeight::NORMAL)),
                ),
        );
        if lane.selected {
            let y = [px(38.25), px(112.75)][i];
            art = art.child(
                div()
                    .absolute()
                    .left(end.dot - px(4.5))
                    .top(y - px(4.5))
                    .size(px(9.))
                    .rounded_full()
                    .bg(t.ink),
            );
        }
    }
    art
}

impl Settings {
    fn private_sample(&self, t: &Theme, cx: &Context<Self>) -> Div {
        let private = self.seen_with(cx).private;
        let exposed = !self.online && !private;
        let art = recipients(
            Lane {
                name: "Provider DNS",
                caption: if exposed {
                    "Might see the name"
                } else {
                    "Not asked"
                },
                selected: exposed,
            },
            Lane {
                name: "ACME DNS",
                caption: if self.online {
                    "Gets the name"
                } else {
                    "Tunnel off"
                },
                selected: self.online,
            },
            Site::Acme,
            t,
        );
        let (title, end) = if self.online {
            (
                "Only ACME would get the name.",
                "ACME would look it up inside the tunnel. This setting only matters while ACME is off.",
            )
        } else if private {
            (
                "The name would stay on your computer.",
                "With ACME off, the lookup would stop here. The wiki wouldn’t open.",
            )
        } else {
            (
                "Your provider might see the name.",
                "With ACME off, the name could leave your computer, and the wiki still wouldn’t open.",
            )
        };
        sample(
            self.example_head(Titled::KeepPrivate, t, cx),
            art,
            copy(
                title,
                format!("wiki.acme.internal is a company name. {end}"),
            )
            .child(self.scenarios(false, t, cx)),
            t.surface,
        )
    }

    pub(super) fn illustration(&self, key: Titled, t: &Theme, cx: &Context<Self>) -> Option<Div> {
        let head = || self.example_head(key, t, cx);
        let shown = self.seen_with(cx);
        Some(match key {
            Titled::DirectWait => self.wait_sample(shown.wait, t, cx),
            Titled::TwoAnswer => self.both(self.preview(cx), t, cx),
            Titled::KeepPrivate => self.private_sample(t, cx),
            Titled::FindUnknown => unknown(head(), shown.unknown, self.preview(cx).first, t),
            Titled::HideNames => sharing(head(), shown.hide, t),
            Titled::ForgetUnused => div()
                .mt(px(12.))
                .p(px(16.))
                .rounded(px(8.))
                .bg(t.surface)
                .child(forgotten(self.model.read(cx).setting("forget_after_days"))),
            _ => return None,
        })
    }

    fn scenarios(&self, site: bool, t: &Theme, cx: &Context<Self>) -> Div {
        let labels = if site {
            ["Public site", "Internal site"]
        } else {
            ["ACME is on", "ACME is off"]
        };
        let first = if site { !self.internal } else { self.online };
        let mut actions = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .mt(px(8.))
            .child(note("In this example:", t.muted));
        for (i, label) in labels.into_iter().enumerate() {
            let selected = first == (i == 0);
            actions = actions.child(
                chip(label.into(), label, selected, t)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if site {
                            this.transitions.replay(Titled::DirectWait);
                            this.internal = i == 1
                        } else {
                            this.transitions.replay(Titled::KeepPrivate);
                            this.online = i == 0
                        }
                        cx.notify()
                    }))
                    .test_support(),
            );
        }
        actions
    }

    /// IT lets ACME learn only its own names, so a public site could go only
    /// through Nordbank.
    fn wait_sample(&self, wait: Duration, t: &Theme, cx: &Context<Self>) -> Div {
        let site = if self.internal {
            self.preview(cx).first
        } else {
            Site::Bank
        };
        let direct = !self.internal && wait >= PUBLIC_REPLY;
        let story = if self.internal {
            inside(site, wait)
        } else {
            public(direct, wait)
        };
        let missed = format!("No reply in {} s", wait.as_secs());
        let tried = format!("Tried after {} s", wait.as_secs());
        let lanes = [
            Lane {
                name: "Direct",
                caption: if direct { "Reply in 2.5 s" } else { &missed },
                selected: direct,
            },
            Lane {
                name: if site == Site::Bank {
                    "Via Nordbank"
                } else {
                    "Via ACME"
                },
                caption: if direct {
                    "Not tried"
                } else if self.internal {
                    "Answers"
                } else {
                    &tried
                },
                selected: self.internal,
            },
        ];
        let end = Destination {
            label: story.endpoint_label,
            dot: self.transitions.dot(Titled::DirectWait),
        };
        sample(
            self.example_head(Titled::DirectWait, t, cx),
            routes(story.source, end, &lanes, t),
            copy(story.title, story.body).child(self.scenarios(true, t, cx)),
            t.surface,
        )
    }
}

/// How long the example's public site takes to reply.
const PUBLIC_REPLY: Duration = Duration::from_millis(2500);

fn forgotten(days_text: &str) -> String {
    if matches!(days_text, "never") {
        return "Learned hosts stay until you forget them.".to_owned();
    }
    let unit = if matches!(days_text, "1") {
        "day"
    } else {
        "days"
    };
    format!(
        "After {days_text} {unit} without traffic, Crake forgets the route. Next time it tries the host directly first."
    )
}

/// A value an example can be seen with, or where it takes place.
pub(super) fn chip(
    id: gpui_kit::ElementId,
    label_text: &str,
    selected: bool,
    t: &Theme,
) -> crate::motion::Hover {
    let (edge, ink) = if selected {
        (t.accent, t.accent)
    } else {
        (t.line_strong, t.ink)
    };
    div()
        .id(id)
        .text_size(px(13.))
        .px(px(10.))
        .py(px(6.))
        .border_1()
        .rounded(px(6.))
        .border_color(edge)
        .text_color(ink)
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .active(|s| s.bg(t.accent_soft).border_color(t.accent))
        .feedback()
        .timed(super::learning::HOVER)
        .fill(t.panel, t.surface)
        .keys()
        .child(label_text.to_owned())
}

struct Story {
    source: &'static str,
    endpoint_label: &'static str,
    title: String,
    body: String,
}

fn inside(site: Site, wait: Duration) -> Story {
    let (source, host) = match site {
        Site::Bank => (
            include_str!("art/inside-bank.svg"),
            "builds.nordbank.example",
        ),
        Site::Acme => (include_str!("art/inside.svg"), "builds.acme.internal"),
    };
    let name = site.label();
    Story {
        source,
        endpoint_label: "Internal site",
        title: format!("Only {name} would reach this site."),
        body: format!(
            "{host} is inside {name}’s network. Crake would wait {}\u{a0}s, then try {name}. A longer wait would only delay that.",
            wait.as_secs()
        ),
    }
}

fn public(direct: bool, wait: Duration) -> Story {
    let (source, title, end) = if direct {
        (
            include_str!("art/direct.svg"),
            "The public site would stay direct.",
            format!(
                "Within {}\u{a0}s it answers directly, so no tunnel would see it.",
                wait.as_secs()
            ),
        )
    } else {
        (
            include_str!("art/probe.svg"),
            "Crake would try Nordbank too.",
            format!(
                "After {}\u{a0}s Crake would try Nordbank. Nordbank would see the site’s address, and carry the site if it answered.",
                wait.as_secs()
            ),
        )
    };
    Story {
        source,
        endpoint_label: "Public site",
        title: title.to_owned(),
        body: format!("Say news.example takes 2.5 seconds to reply. {end}"),
    }
}
