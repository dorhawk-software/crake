//! Driving the app as a person would, on GPUI's test platform: waiting,
//! clicking, typing, the panel and the sign-in window. The Linux journey
//! (`journey_tests.rs`) and Windows' (`windows_journey.rs`) are made of
//! these.

use std::time::{Duration, Instant};

use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, AppContext, Entity, Render, TestAppContext};

use crate::model::{Model, RowKind};
use crate::new_tunnel::NewTunnel;
use crate::tunnel_detail::TunnelDetail;
use crate::{Request, Shell, panel, signin_view};

/// Let the app and craked work until `done` holds; `what` names the step.
pub(crate) fn until(
    cx: &mut TestAppContext,
    what: &str,
    wait: Duration,
    done: impl Fn(&mut TestAppContext) -> bool,
) {
    let end = Instant::now() + wait;
    loop {
        cx.run_until_parked();
        if done(cx) {
            return;
        }
        assert!(Instant::now() < end, "never: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

pub(crate) fn model(cx: &mut TestAppContext) -> Model {
    cx.read(|cx| cx.global::<Shell>().model.read(cx).clone())
}

pub(crate) fn request(cx: &mut TestAppContext, r: Request) {
    cx.update(|cx| cx.global::<Shell>().requests.send_blocking(r).unwrap());
    cx.run_until_parked();
}

/// The open window whose view is a `V`, and that view.
pub(crate) fn window<V: 'static + Render>(
    cx: &mut TestAppContext,
) -> Option<(AnyWindowHandle, Entity<V>)> {
    cx.update(|cx| {
        cx.windows().into_iter().find_map(|w| {
            let typed = w.downcast::<V>()?;
            Some((w, typed.root(cx).ok()?))
        })
    })
}

pub(crate) fn wait_window<V: 'static + Render>(
    cx: &mut TestAppContext,
    what: &str,
) -> (AnyWindowHandle, Entity<V>) {
    until(cx, what, Duration::from_secs(10), |cx| {
        window::<V>(cx).is_some()
    });
    window::<V>(cx).unwrap()
}

pub(crate) fn click(
    cx: &mut TestAppContext,
    w: AnyWindowHandle,
    id: impl Into<gpui_kit::ElementId>,
) {
    let id = id.into();
    let w = settle(cx, w);
    slid_into_view(cx, w, &id);
    if std::env::var_os("CRAKE_JOURNEY_DEBUG").is_some() {
        cx.update_window(w, |_, window, cx| {
            window.render_frame(cx);
            let found = window
                .try_find(id.clone())
                .map(|e| (e.bounds(), e.visible()));
            eprintln!(
                "click {id:?}: viewport {:?}, element {found:?}",
                window.viewport_size()
            );
        })
        .unwrap();
    }
    cx.update_window(w, |_, window, cx| window.click(id, cx))
        .unwrap();
    cx.run_until_parked();
}

/// What slides open (tunnel detail's "Add a host") is pressed once it's
/// there and stands still, as a person does. The clock moves only for what
/// isn't in view yet: the app's own waits stay the journey's to end.
fn slid_into_view(cx: &mut TestAppContext, w: AnyWindowHandle, id: &gpui_kit::ElementId) {
    const FRAME: Duration = Duration::from_millis(16);
    const FRAMES_TO_OPEN: usize = 60;
    let mut before = in_view(cx, w, id);
    if before.is_some() {
        return;
    }
    for _ in 0..FRAMES_TO_OPEN {
        cx.executor().advance_clock(FRAME);
        settle(cx, w);
        let now = in_view(cx, w, id);
        if now.is_some() && now == before {
            return;
        }
        before = now;
    }
}

/// Where `id` is drawn, if any of it is in view.
fn in_view(
    cx: &mut TestAppContext,
    w: AnyWindowHandle,
    id: &gpui_kit::ElementId,
) -> Option<gpui_kit::Bounds<gpui_kit::Pixels>> {
    cx.update_window(w, |_, window, cx| {
        window.render_frame(cx);
        let found = window.try_find(id.clone()).filter(|e| e.visible());
        found.map(|e| e.bounds())
    })
    .unwrap()
}

/// A few frames, as a screen would draw them: a window that fits itself
/// to its content (New tunnel) resizes on the frame after it measures.
/// GPUI's test platform takes a resize without telling the window, as a
/// window system's configure event would: it's delivered here. Returns the
/// window to go on with (`shown`).
pub(crate) fn settle(cx: &mut TestAppContext, w: AnyWindowHandle) -> AnyWindowHandle {
    let mut w = w;
    for _ in 0..3 {
        w = shown(cx, w);
        let asked = cx
            .update_window(w, |_, window, cx| {
                window.render_frame(cx);
                let asked = window.bounds().size;
                (asked != window.viewport_size()).then_some(asked)
            })
            .unwrap();
        // What waits for the next frame (the panel's fit) runs with it.
        cx.update_window(w, |_, window, cx| {
            window.simulate_next_frame(cx);
        })
        .unwrap();
        w = shown(cx, w);
        if let Some(size) = asked {
            cx.simulate_window_resize(w, size);
        }
        cx.run_until_parked();
    }
    shown(cx, w)
}

/// The window a person sees where `w` was. Opening upward (Windows), a
/// panel GPUI's test platform can't resize in place reopens at its measured
/// height (`refit_panel`): the old handle then names a window that's gone.
fn shown(cx: &mut TestAppContext, w: AnyWindowHandle) -> AnyWindowHandle {
    cx.update(|cx| {
        if w.downcast::<panel::Panel>().is_none() || cx.windows().contains(&w) {
            return w;
        }
        cx.global::<Shell>().panel.unwrap_or(w)
    })
}

pub(crate) fn type_into(
    cx: &mut TestAppContext,
    w: AnyWindowHandle,
    field: Entity<gpui_kit::component::input::InputState>,
    text: &str,
) {
    cx.update_window(w, |_, window, cx| {
        field.update(cx, |f, cx| f.focus(window, cx));
        window.render_frame(cx);
        window.input(text, cx);
    })
    .unwrap();
    cx.run_until_parked();
}

/// The panel, opened the way the tray icon opens it.
pub(crate) fn panel(cx: &mut TestAppContext) -> AnyWindowHandle {
    if window::<panel::Panel>(cx).is_none() {
        // A tray click within half a second of the panel closing on blur
        // means "close" (the click takes focus first; windows.rs): a person
        // clicks later than that.
        let blurred = cx.read(|cx| cx.global::<Shell>().panel_blurred.map(|t| t.elapsed()));
        if let Some(ago) = blurred {
            std::thread::sleep(Duration::from_millis(600).saturating_sub(ago));
        }
        request(cx, Request::Panel(None));
    }
    wait_window::<panel::Panel>(cx, "the panel opens").0
}

pub(crate) fn state(cx: &mut TestAppContext, tunnel: &str) -> String {
    model(cx)
        .tunnels
        .iter()
        .find(|t| t.name == tunnel)
        .map(|t| t.state.clone())
        .unwrap_or_default()
}

pub(crate) fn index(cx: &mut TestAppContext, tunnel: &str) -> usize {
    model(cx)
        .tunnels
        .iter()
        .position(|t| t.name == tunnel)
        .expect("listed")
}

/// The sign-in window of that tunnel (another's may still be open: a
/// window that's done closes on a timer, which the test platform runs only
/// when its clock is moved).
pub(crate) fn sign_in_of(
    cx: &mut TestAppContext,
    tunnel: &str,
) -> (AnyWindowHandle, Entity<signin_view::SignIn>) {
    let find = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            cx.windows().into_iter().find_map(|w| {
                let view = w.downcast::<signin_view::SignIn>()?.root(cx).ok()?;
                (view.read(cx).tunnel() == tunnel).then_some((w, view))
            })
        })
    };
    until(
        cx,
        &format!("{tunnel}'s sign-in opens"),
        Duration::from_secs(10),
        |cx| find(cx).is_some(),
    );
    find(cx).unwrap()
}

/// Not signed in after all, on a gateway trusted before: asked for the
/// password straight away (its certificate is remembered, never asked
/// about again), then Cancel, as a person would. Until 2026-10-27 every
/// sign-in asked about the certificate, and this step said "Don't connect".
pub(crate) fn decline(
    cx: &mut TestAppContext,
    w: AnyWindowHandle,
    view: &Entity<signin_view::SignIn>,
) {
    use crate::signin::Ask;
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        let stage = view.read_with(cx, |v, _| v.stage().clone());
        if let signin_view::Stage::Asking(p) = &stage {
            assert_eq!(p.ask, Ask::Secret, "asked before the password");
            break;
        }
        assert!(
            Instant::now() < end && !matches!(stage, signin_view::Stage::Failed { .. }),
            "never asked for the password: {stage:?}"
        );
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(20));
    }
    click(cx, w, "cancel");
}

/// Sign in as the window asks: trust the gateway, give the password.
pub(crate) fn sign_in(cx: &mut TestAppContext) {
    use crate::signin::Ask;
    let (w, view) = wait_window::<signin_view::SignIn>(cx, "the sign-in window opens");
    let asked = |cx: &mut TestAppContext, want: fn(&Ask) -> bool| {
        view.read_with(
            cx,
            |v, _| matches!(v.stage(), signin_view::Stage::Asking(p) if want(&p.ask)),
        )
    };
    let trust = |cx: &mut TestAppContext| asked(cx, |a| matches!(a, Ask::TrustServer { .. }));
    let end = Instant::now() + Duration::from_secs(20);
    while !trust(cx) {
        let stage = view.read_with(cx, |v, _| v.stage().clone());
        assert!(
            Instant::now() < end && !matches!(stage, signin_view::Stage::Failed { .. }),
            "never asked to trust the gateway: {stage:?}"
        );
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(20));
    }
    click(cx, w, "yes");
    until(
        cx,
        "asked for the password",
        Duration::from_secs(20),
        |cx| asked(cx, |a| *a == Ask::Secret),
    );
    cx.update_window(w, |_, window, cx| {
        window.render_frame(cx);
        window.input("hunter2", cx);
    })
    .unwrap();
    // The following connection expects a kept password. F1 asks first.
    click(cx, w, "remember");
    click(cx, w, "continue");
}

/// Settings → Diagnostics → "Save report…": the file the platform's
/// dialog gives, written once craked has said its part. Its text; Settings
/// closed again.
pub(crate) fn save_a_report(cx: &mut TestAppContext) -> String {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("crake-report.txt");
    request(cx, crate::Request::Settings);
    let (s, _) = wait_window::<crate::settings_view::Settings>(cx, "Settings opens");
    click(
        cx,
        s,
        (
            "section",
            crate::settings_view::Section::Diagnostics.position(),
        ),
    );
    click(cx, s, "report");
    let chosen = file.clone();
    cx.simulate_new_path_selection(move |_| Some(chosen));
    // The internet tried, and each tunnel's name: seconds, more where
    // nothing answers.
    until(cx, "the report saved", Duration::from_secs(90), |_| {
        file.exists()
    });
    // macOS' own window buttons close it there (`chrome`); Crake's × elsewhere.
    if cx.read(crate::chrome::system_buttons) {
        cx.update_window(s, |_, window, _| window.remove_window())
            .unwrap();
    } else {
        click(cx, s, "close");
    }
    until(cx, "Settings closed", Duration::from_secs(10), |cx| {
        window::<crate::settings_view::Settings>(cx).is_none()
    });
    std::fs::read_to_string(&file).unwrap()
}

/// The decision's Undo or Redo is off for now: its row says so, and has no
/// button to press.
pub(crate) fn paused_route(cx: &mut TestAppContext, p: AnyWindowHandle, i: usize) {
    cx.update_window(p, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(("paused", i)).is_some());
        assert!(window.try_find(("act", i)).is_none());
    })
    .unwrap();
}

/// Crake's first route says so under it in the panel, once
/// (tray-panel.html?moment=first): `host`'s, if it's the first this
/// system's craked knows of, and Got it puts it away. Where craked's log
/// already held routes (Windows' service keeps its log across the
/// scenarios run before the journey, 2026-10-29), nothing is said.
pub(crate) fn first_route_got_it(cx: &mut TestAppContext, host: &str) {
    let first = model(cx).first_route().map(|e| e.hosts.clone());
    let p = panel(cx);
    if first.is_none() {
        let shown = cx
            .update_window(p, |_, window, cx| {
                window.render_frame(cx);
                window.try_find("first-route-got-it").is_some()
            })
            .unwrap();
        assert!(!shown, "a first route said where there were others");
        return;
    }
    assert_eq!(
        first.as_deref(),
        Some(&[host.to_owned()][..]),
        "the first route"
    );
    click(cx, p, "first-route-got-it");
    until(
        cx,
        "the first route's notice put away",
        Duration::from_secs(10),
        |cx| {
            cx.read(|cx| {
                cx.global::<crate::prefs::Prefs>()
                    .dismissed
                    .contains(panel::FIRST_ROUTE)
            })
        },
    );
}

/// The rules stay available even when the OS cannot list open connections.
pub(crate) fn traffic_details(cx: &mut TestAppContext, traffic: AnyWindowHandle) {
    click(cx, traffic, "traffic-details");
    click(cx, traffic, "tab-rules");
    cx.update_window(traffic, |_, window, cx| window.press("escape", cx))
        .unwrap();
    cx.run_until_parked();
}

/// Follow a decision into the log with the same press on every platform.
pub(crate) fn linked_log(cx: &mut TestAppContext) {
    let tray = panel(cx);
    click(cx, tray, ("decision-time", 0_usize));
    let (log, _) = wait_window::<crate::log_view::Log>(cx, "decision time opens the log");
    settle(cx, log);
    cx.update_window(log, |_, window, cx| {
        window.render_frame(cx);
        assert!(
            window.find("log-destination").visible(),
            "the selected decision is in view"
        );
    })
    .unwrap();
}

/// The log's Copy for helpdesk: its preview, the hosts shown again,
/// copied and closed. Returns what was copied.
pub(crate) fn copy_for_helpdesk(cx: &mut TestAppContext, log: AnyWindowHandle) -> String {
    for id in ["helpdesk", "hide-log-hosts", "copy-log", "close-report"] {
        click(cx, log, id);
    }
    cx.read_from_clipboard()
        .and_then(|c| c.text())
        .expect("Copy for helpdesk puts text on the clipboard")
}

/// The log's "Show in ACME" on a routed host's row: tunnel detail opens on
/// that host (log.html?pointed=13:21).
pub(crate) fn show_in(cx: &mut TestAppContext, log: AnyWindowHandle, host: &str) {
    let key = model(cx)
        .log_days(crate::model::Show::Everything, None, "")
        .into_iter()
        // Today's rows: earlier days may be folded away.
        .filter(|d| d.title == "Today")
        .find_map(|d| {
            d.rows.into_iter().find_map(|r| {
                let shown = r.show_in.as_ref().is_some_and(|(_, h)| h == host);
                shown.then(|| format!("{}|{}|{}|{}", d.title, r.at, r.index, r.text))
            })
        })
        .expect("a routed row for the host");
    click(
        cx,
        log,
        gpui_kit::SharedString::from(format!("show-in:{key}")),
    );
    let (_, view) =
        wait_window::<crate::tunnel_detail::TunnelDetail>(cx, "tunnel detail opens on the host");
    until(cx, "the host's row shown", Duration::from_secs(10), |cx| {
        view.read_with(cx, |v, _| v.shown_host() == Some(host))
    });
}

/// Two names at git's address, asked of ACME's DNS by `ask`: its row says
/// "and 1 more", and opens (issue #38; every name under git.acme.internal
/// is answered alike).
pub(crate) fn every_name_of_git(cx: &mut TestAppContext, ask: &dyn Fn(&'static str)) {
    ask("git.acme.internal");
    ask("code.git.acme.internal");
    request(cx, Request::OpenDetail("acme".into(), None));
    let detail = wait_window::<TunnelDetail>(cx, "tunnel detail opens").0;
    click(cx, detail, ("tab", 0usize));
    // As the open window asks by itself every few seconds.
    request(cx, Request::Detail("acme".into()));
    let more = |cx: &mut TestAppContext| {
        let mut rows = 0..20usize;
        rows.find(|row| found(cx, detail, ("names-more", *row)))
    };
    until(cx, "and 1 more", Duration::from_secs(10), |cx| {
        more(cx).is_some()
    });
    let row = more(cx).unwrap();
    click(cx, detail, ("names-more", row));
    until(cx, "the other name", Duration::from_secs(10), |cx| {
        found(cx, detail, ("also-name", 0usize))
    });
    click(cx, detail, ("names-more", row));
}

/// What `name` resolves to, asked as an app asks the system.
#[cfg(not(target_os = "linux"))]
pub(crate) fn look_up(name: &'static str) -> Vec<String> {
    std::thread::spawn(move || {
        use std::net::ToSocketAddrs as _;
        (name, 80)
            .to_socket_addrs()
            .map(|a| a.map(|a| a.ip().to_string()).collect())
            .unwrap_or_default()
    })
    .join()
    .unwrap_or_default()
}

/// A short name: "git", typed on its own, is asked about in the panel's
/// notice that waits for you (waiting-for-you.html), with the amber
/// triangle on the bird; its "Use ACME's" makes it ACME's
/// git.acme.internal (10.40.1.10), and tunnel detail's Short names
/// forgets it. `look_up` finds a name's addresses: the system's
/// (`look_up` above), or, in Linux's journey (a container without
/// resolved), craked's answer as the hush link gives it.
pub(crate) fn short_name(cx: &mut TestAppContext, look_up: &dyn Fn(&'static str) -> Vec<String>) {
    // The notice and the place of ACME's "Use" in it.
    let asked = |cx: &mut TestAppContext| {
        model(cx).waiting().iter().enumerate().find_map(|(i, w)| {
            let j = w.choices.iter().position(|(t, _)| t == "acme")?;
            (w.name == "git").then_some(i * crate::panel::QUESTION_CHOICES + j)
        })
    };
    until(cx, "asked about git", Duration::from_secs(20), |cx| {
        asked(cx).is_some() || {
            look_up("git");
            false
        }
    });
    assert_eq!(
        model(cx).shape().badged().1,
        Some(crate::tray::Badge::Warning),
        "the bird says it needs you"
    );
    // The scenarios, run before in the same job, chose git too: wait for
    // this answer's line, not an older one.
    let chosen = |cx: &mut TestAppContext| {
        model(cx)
            .log
            .iter()
            .filter(|e| e.message == "git is git.acme.internal now.")
            .count()
    };
    let before = chosen(cx);
    let p = panel(cx);
    let i = asked(cx).unwrap();
    click(cx, p, ("question-use", i));
    until(cx, "git is ACME's", Duration::from_secs(10), |cx| {
        chosen(cx) > before
    });
    // Its notice goes once answered (another name's may wait: say which).
    let waiting: Vec<(String, String)> = model(cx)
        .waiting()
        .into_iter()
        .map(|w| (w.name, w.entry.message))
        .collect();
    assert!(
        waiting.iter().all(|(name, _)| name != "git"),
        "git's notice goes once answered; waiting: {waiting:?}"
    );
    until(cx, "git found as ACME's", Duration::from_secs(10), |_| {
        look_up("git").iter().any(|a| a == "10.40.1.10")
    });
    request(cx, Request::OpenDetail("acme".into(), None));
    let (d, _) = wait_window::<crate::tunnel_detail::TunnelDetail>(cx, "tunnel detail opens");
    until(cx, "git in Short names", Duration::from_secs(10), |cx| {
        model(cx)
            .host_rows
            .get("acme")
            .is_some_and(|rows| rows.iter().any(|r| r.kind == RowKind::Short))
    });
    click(cx, d, ("tab", 3usize));
    click(cx, d, ("forget", 0usize));
    until(cx, "git forgotten", Duration::from_secs(10), |cx| {
        model(cx).log.iter().any(|e| e.message == "Forgot git.")
    });
    // Back on Learned: the window keeps its tab when it opens again.
    click(cx, d, ("tab", 0usize));
}

/// New tunnel's virtual machine, on the way to the tunnel a journey adds
/// (every system; the ssh hosts are the tests' own, `new_tunnel::vm`):
/// Another machine, A virtual machine, a host from the ssh settings, its
/// answer. Then back at the top with every protocol shown, for the journey
/// to choose its own.
pub(crate) fn a_virtual_machine_on_the_way(cx: &mut TestAppContext, w: AnyWindowHandle) {
    show_the_protocol(cx, w, "protocol-link");
    scroll_new_tunnel(cx, w, To::End);
    click(cx, w, "protocol-link");
    scroll_new_tunnel(cx, w, To::Top);
    click(cx, w, "use-protocol");
    for id in ["machine-vm", "ssh-host-acme-box"] {
        scroll_new_tunnel(cx, w, To::End);
        click(cx, w, id);
    }
    assert!(
        found(cx, w, "ssh-answer"),
        "acme-box's answer under the hosts"
    );
    scroll_new_tunnel(cx, w, To::Top);
    // Chosen, Another machine folds the rest away.
    show_the_protocol(cx, w, ("protocol", 1usize));
}

/// Where New tunnel's body is scrolled to.
enum To {
    Top,
    End,
}

/// Far enough to scroll New tunnel's body to either end.
// literal: more than any step of New tunnel is tall
const BODY_END: f32 = 4000.;

/// Opens "Choose the protocol yourself" when `id` is folded away.
fn show_the_protocol(
    cx: &mut TestAppContext,
    w: AnyWindowHandle,
    id: impl Into<gpui_kit::ElementId>,
) {
    if !found(cx, w, id) {
        click(cx, w, "protocols-more");
    }
}

fn scroll_new_tunnel(cx: &mut TestAppContext, w: AnyWindowHandle, to: To) {
    let by = match to {
        To::Top => BODY_END,
        To::End => -BODY_END,
    };
    settle(cx, w);
    cx.update_window(w, |_, window, cx| {
        window.render_frame(cx);
        window.scroll(
            "body",
            gpui_kit::ScrollDelta::Pixels(gpui_kit::point(gpui_kit::px(0.), gpui_kit::px(by))),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
}

fn found(cx: &mut TestAppContext, w: AnyWindowHandle, id: impl Into<gpui_kit::ElementId>) -> bool {
    let id = id.into();
    cx.update_window(w, |_, window, cx| {
        window.render_frame(cx);
        window.try_find(id).is_some()
    })
    .unwrap()
}

/// "Only what I list" chosen in Edit for Globex (`tunnel`, off), then "Change
/// the list…" in its window: Edit opens at the lists, and a host left out
/// is saved (design/proposals/what-may-go-through.html).
// practices-allow types: a tunnel's name, as the journeys' other steps take it
pub(crate) fn what_may_go_through(cx: &mut TestAppContext, tunnel: &str) {
    let closed = |cx: &mut TestAppContext| {
        until(cx, "Edit closed", Duration::from_secs(10), |cx| {
            window::<NewTunnel>(cx).is_none()
        });
    };
    closed(cx);
    request(cx, Request::NewTunnel(Some(tunnel.into())));
    let edit = wait_window::<NewTunnel>(cx, "Edit opens").0;
    // The height a full HD screen grants, as in the journeys' New tunnel.
    let tall = gpui_kit::size(gpui_kit::px(720.), gpui_kit::px(1000.));
    cx.simulate_window_resize(edit, tall);
    click(cx, edit, "next");
    click(cx, edit, "next");
    click(cx, edit, ("mode", 2usize));
    list(cx, "add-listed", "10.40.1.0/24");
    click(cx, edit, "next");
    closed(cx);

    request(cx, Request::OpenDetail(tunnel.into(), None));
    let detail = wait_window::<TunnelDetail>(cx, "its window opens").0;
    click(cx, detail, "change-list");
    let edit = wait_window::<NewTunnel>(cx, "Edit opens at the lists").0;
    cx.simulate_window_resize(edit, tall);
    list(cx, "add-never", "10.40.1.12");
    click(cx, edit, "next");
    until(cx, "both lists saved", Duration::from_secs(10), |cx| {
        let tunnels = model(cx).tunnels;
        let own = tunnels
            .into_iter()
            .find(|t| t.name == tunnel)
            .map(|t| t.own);
        // practices-allow types: the tunnel's fields as craked's API carries them
        let saved = |field: &str| own.as_ref().and_then(|own| own.get(field).cloned());
        saved("list").as_deref() == Some("10.40.1.0/24")
            && saved("except").as_deref() == Some("10.40.1.12")
    });
    closed(cx);
}

/// Typed into the list that "Add" button opens in Edit, then Enter.
// practices-allow types: an element's name and what's typed, in a test
fn list(cx: &mut TestAppContext, add: &'static str, entry: &str) {
    let (edit, view) = wait_window::<NewTunnel>(cx, "Edit is open");
    click(cx, edit, add);
    let field = view.read_with(cx, |v, _| v.list_field_for_tests());
    type_into(cx, edit, field, entry);
    cx.update_window(edit, |_, window, cx| window.press("enter", cx))
        .unwrap();
    cx.run_until_parked();
}
