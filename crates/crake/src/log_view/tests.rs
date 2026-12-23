//! The log in a headless window, with the design's sample
//! (model::demo_log_whole_day): its filters show what the model says they should,
//! and Copy for helpdesk copies what's shown.

use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, ElementId, TestAppContext, WindowOptions};

use super::*;
use crate::model::Show;

struct Opened {
    window: AnyWindowHandle,
    view: Entity<Log>,
    model: Entity<Model>,
}

fn open(cx: &mut TestAppContext) -> Opened {
    open_with(cx, crate::model::demo_log_whole_day())
}

fn open_with(cx: &mut TestAppContext, sample: Model) -> Opened {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_global(crate::chrome::Chrome {
            system_buttons: false,
        });
        cx.set_global(crate::prefs::Prefs {
            scratch: true,
            ..Default::default()
        });
    });
    let model = cx.new(|_| sample);
    let shown = model.clone();
    let (window, view) = cx.update(|cx| {
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| Log::new(shown, window, cx))
        })
        .expect("a window")
    });
    cx.run_until_parked();
    Opened {
        window,
        view,
        model,
    }
}

/// Days as titles and row texts, to compare.
fn texts(days: &[Day]) -> Vec<(String, Vec<String>)> {
    days.iter()
        .map(|d| {
            (
                d.title.clone(),
                d.rows.iter().map(|r| r.text.clone()).collect(),
            )
        })
        .collect()
}

impl Opened {
    fn click(&self, id: impl Into<ElementId>, cx: &mut TestAppContext) {
        let id = id.into();
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    /// Enter pressed and let go: GPUI clicks the control in focus then.
    fn enter(&self, cx: &mut TestAppContext) {
        cx.simulate_keystrokes(self.window, "enter");
        let keystroke = gpui_kit::Keystroke::parse("enter").unwrap();
        cx.update_window(self.window, |_, window, cx| {
            let up = gpui_kit::PlatformInput::KeyUp(gpui_kit::KeyUpEvent { keystroke });
            window.dispatch_event(up, cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    fn shown(&self, cx: &mut TestAppContext) -> Vec<(String, Vec<String>)> {
        self.view.update(cx, |log, cx| texts(&log.days(cx)))
    }

    fn expected(
        &self,
        cx: &mut TestAppContext,
        show: Show,
        tunnel: Option<&str>,
        search: &str,
    ) -> Vec<(String, Vec<String>)> {
        self.model
            .read_with(cx, |m, _| texts(&m.log_days(show, tunnel, search)))
    }
}

#[gpui_kit::test]
fn a_tray_time_reveals_the_row_even_after_a_search(cx: &mut TestAppContext) {
    let w = open(cx);
    let at = w.model.read_with(cx, |model, _| {
        model.log.first().unwrap().ts.parse().unwrap()
    });
    cx.update_window(w.window, |_, window, cx| {
        w.view.update(cx, |view, cx| {
            view.search.update(cx, |search, cx| {
                search.set_value("unmatched.example", window, cx)
            });
            view.go_to(at, window, cx);
        });
        window.render_frame(cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(w.window, |_, window, cx| {
        window.simulate_next_frame(cx);
        window.render_frame(cx);
        let row = window.find("log-destination").bounds();
        let list = window.find("days").bounds();
        assert!(
            row.top() >= list.top() - px(1.) && row.bottom() <= list.bottom() + px(1.),
            "target {row:?} outside log {list:?}"
        );
    })
    .unwrap();
}

#[gpui_kit::test]
fn each_filter_shows_its_kind(cx: &mut TestAppContext) {
    let w = open(cx);
    let everything = w.expected(cx, Show::Everything, None, "");
    assert!(everything.len() >= 2, "the sample spans days");
    assert_eq!(w.shown(cx), everything);
    for (i, show) in Show::ALL.into_iter().enumerate() {
        w.click(("show", i), cx);
        assert_eq!(w.view.read_with(cx, |l, _| l.show), show);
        assert_eq!(w.shown(cx), w.expected(cx, show, None, ""), "{show:?}");
    }
}

#[gpui_kit::test]
fn one_tunnel_and_a_search(cx: &mut TestAppContext) {
    let w = open(cx);
    let first = w.model.read_with(cx, |m, _| m.tunnels[0].name.clone());
    w.click("tunnel", cx);
    w.click(("tunnel-option", 1usize), cx);
    assert_eq!(
        w.view.read_with(cx, |l, _| l.tunnel.clone()),
        Some(first.clone())
    );
    let only = w.expected(cx, Show::Everything, Some(&first), "");
    assert_eq!(w.shown(cx), only);
    assert_ne!(
        only,
        w.expected(cx, Show::Everything, None, ""),
        "it narrows"
    );

    // Back to all, then search.
    w.click("tunnel", cx);
    w.click(("tunnel-option", 0usize), cx);
    assert_eq!(w.view.read_with(cx, |l, _| l.tunnel.clone()), None);
    let input = w.view.read_with(cx, |l, _| l.search.clone());
    cx.update_window(w.window, |_, window, cx| {
        input.update(cx, |f, cx| f.focus(window, cx));
        window.render_frame(cx);
        window.input("git", cx);
    })
    .unwrap();
    cx.run_until_parked();
    let found = w.expected(cx, Show::Everything, None, "git");
    assert_eq!(w.shown(cx), found);
    assert!(
        found.iter().any(|(_, rows)| !rows.is_empty()),
        "the sample has a git host"
    );
}

/// One earlier day at first; the rest on request.
#[gpui_kit::test]
fn earlier_days_on_request(cx: &mut TestAppContext) {
    // The sample, and the same first entry three and four days ago.
    let mut sample = crate::model::demo_log_whole_day();
    let first = sample.log[0].clone();
    for days in [4, 3] {
        let at = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * days);
        let mut e = first.clone();
        e.ts = at.to_string();
        sample.log.insert(0, e);
    }
    let w = open_with(cx, sample);
    assert!(w.shown(cx).len() > 2, "today and more than one earlier day");
    assert!(!w.view.read_with(cx, |l, _| l.earlier_days));
    // At the end of the list: scrolled to, as a user would.
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        let down = gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(0.), px(-4000.)));
        window.scroll("days", down, cx);
    })
    .unwrap();
    cx.run_until_parked();
    w.click("earlier", cx);
    assert!(w.view.read_with(cx, |l, _| l.earlier_days));
}

#[gpui_kit::test]
fn copy_for_helpdesk_and_close(cx: &mut TestAppContext) {
    let w = open(cx);
    w.click("helpdesk", cx);
    let copied = cx
        .read_from_clipboard()
        .and_then(|c| c.text())
        .expect("text on the clipboard");
    let want = w.view.update(cx, |log, cx| log.as_text(cx));
    // The first line is the time it was copied.
    let body = |s: &str| s.lines().skip(1).collect::<Vec<_>>().join("\n");
    assert_eq!(body(&copied), body(&want));
    assert!(copied.starts_with("Crake log, "));

    let closed = std::rc::Rc::new(std::cell::Cell::new(false));
    let flag = closed.clone();
    cx.update(|cx| {
        cx.subscribe(&w.view, move |_, _: &Close, _| flag.set(true))
            .detach()
    });
    w.click("close", cx);
    assert!(closed.get());
}

/// With macOS's own window buttons (top left): no × of Crake's, and the
/// title starts after them.
#[gpui_kit::test]
fn with_the_systems_window_buttons(cx: &mut TestAppContext) {
    let w = open(cx);
    cx.update(|cx| {
        cx.set_global(crate::chrome::Chrome {
            system_buttons: true,
        })
    });
    let (close, title) = cx
        .update_window(w.window, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
            (window.try_find("close"), window.find("log-title").bounds())
        })
        .unwrap();
    assert!(close.is_none(), "Crake's own × is there too");
    assert!(
        f32::from(title.origin.x) >= crate::chrome::BUTTONS_WIDTH,
        "\"Log\" starts at {:.0} px, under the system's buttons",
        f32::from(title.origin.x)
    );
    // Level with the buttons, which macOS centres HEADER_HEIGHT / 2 down
    // (`chrome::traffic_lights`); the card's top border (none on Windows) above it.
    let middle = f32::from(title.origin.y + title.size.height / 2.);
    let line = crate::chrome::HEADER_HEIGHT / 2. + crate::chrome::CARD_BORDERS / 2.;
    assert!(
        (middle - line).abs() <= 1.,
        "\"Log\" is centred at {middle:.1} px, the buttons at {line:.1}"
    );
}

/// A routed row's badge, or "Show in ACME" in its place, asks for the
/// tunnel's detail on that host (design/screens/log.html?pointed=13:21);
/// pointed at, the row is lit.
#[gpui_kit::test]
fn a_routed_row_shows_its_host_in_its_tunnel(cx: &mut TestAppContext) {
    let w = open(cx);
    let (key, want) = w.view.update(cx, |log, cx| {
        log.days(cx)
            .into_iter()
            .find_map(|d| {
                d.rows.into_iter().find_map(|r| {
                    let key = rows::RowKey::of(&d.title, &r);
                    r.show_in.map(|s| (key, s))
                })
            })
            .expect("the sample routed a host")
    });
    let asked = std::rc::Rc::new(std::cell::RefCell::new(None));
    let seen = asked.clone();
    cx.update(|cx| {
        cx.subscribe(&w.view, move |_, e: &ShowIn, _| {
            *seen.borrow_mut() = Some((e.0.clone(), e.1.clone()));
        })
        .detach()
    });
    w.view.update(cx, |log, cx| {
        log.pointed = Some(key.clone());
        cx.notify();
    });
    w.click(gpui_kit::SharedString::from(format!("show-in:{key}")), cx);
    assert_eq!(asked.borrow().clone(), Some(want));
}

/// A short name's question (waiting-for-you.html): its row has both
/// tunnels' tags and, while it can still be answered, "Use ACME's" and
/// "Use Nordbank's", Not now in the panel or not; its mark is amber only
/// while the panel's notice shows.
#[gpui_kit::test]
fn a_question_can_be_answered_from_its_row(cx: &mut TestAppContext) {
    let w = open_with(cx, crate::model::demo_moment(crate::model::demo(), "short"));
    let question = |cx: &mut TestAppContext| {
        w.view.update(cx, |log, cx| {
            log.days(cx).into_iter().find_map(|d| {
                d.rows.into_iter().find_map(|r| {
                    let key = rows::RowKey::of(&d.title, &r);
                    r.question.map(|q| (key, q))
                })
            })
        })
    };
    let (key, q) = question(cx).expect("the question's row");
    assert_eq!(q.tags, ["ACME", "Nordbank"]);
    assert!(q.waiting, "its notice shows");
    let asked = std::rc::Rc::new(std::cell::RefCell::new(None));
    let seen = asked.clone();
    cx.update(|cx| {
        cx.subscribe(&w.view, move |_, e: &Asks, _| {
            *seen.borrow_mut() = Some(e.0.clone());
        })
        .detach()
    });
    w.click(
        gpui_kit::SharedString::from(format!("use-short:{key}:nord")),
        cx,
    );
    match asked.borrow().clone() {
        Some(crate::Request::UseShortName(tunnel, short, full)) => assert_eq!(
            (tunnel.as_str(), short.as_str(), full.as_str()),
            ("nord", "expert", "expert.nordbank.internal")
        ),
        other => panic!("{other:?}"),
    }
    // Not now in the panel: still answerable here, no longer amber.
    w.model.update(cx, |m, cx| {
        let e = m.log.iter().rev().find(|e| e.short.is_some()).unwrap();
        let key = crate::model::waiting::key(e);
        m.not_now.insert(key);
        cx.notify();
    });
    let (_, q) = question(cx).unwrap();
    assert!(!q.waiting);
    assert_eq!(q.choices.len(), 2);
}

/// A raced row opens to its race and closes again by a press (the user,
/// 2026-11-30), or by Enter on it; "Show in ACME" on it does neither.
#[gpui_kit::test]
fn a_press_opens_a_rows_race(cx: &mut TestAppContext) {
    let w = open(cx);
    let key = {
        let raced = w.model.read_with(cx, |m, _| rows::raced(m));
        raced
            .into_iter()
            .find(|k| k.to_string().contains("git.acme.internal"))
            .expect("the sample raced a host")
    };
    let opened = |cx: &mut TestAppContext| w.view.read_with(cx, |l, _| l.opened.contains(&key));
    let row = gpui_kit::SharedString::from(format!("row:{key}"));
    let show_in = gpui_kit::SharedString::from(format!("show-in:{key}"));
    w.click(row.clone(), cx);
    assert!(opened(cx), "the press opens it");
    w.enter(cx);
    assert!(!opened(cx), "Enter on the row closes it");
    w.click(row.clone(), cx);
    w.click(show_in, cx);
    assert!(opened(cx), "Show in ACME leaves it open");
    w.click(row, cx);
    assert!(!opened(cx), "a press closes it");
}

/// The line is dotted from where the sample's tunnel came back to where it
/// was lost, and whole where the events are filtered away.
#[gpui_kit::test]
fn a_lost_tunnel_is_a_dotted_stretch(cx: &mut TestAppContext) {
    let w = open(cx);
    let dotted = |show: Show, cx: &mut TestAppContext| {
        w.model.read_with(cx, |m, _| {
            let days = m.log_days(show, None, "");
            let rows = days.into_iter().flat_map(|d| d.rows);
            rows.filter(|r| r.dotted != Default::default())
                .map(|r| r.text)
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(
        dotted(Show::Everything, cx),
        ["ACME is back.", "ACME lost the gateway. Trying again."]
    );
    assert!(dotted(Show::Routed, cx).is_empty());
}
