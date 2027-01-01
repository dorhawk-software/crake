//! The Traffic window in a headless window, with the design's sample
//! (model::demo, its counters from model::live::demo): it asks craked
//! while open, draws each way and its busiest destinations, and lists
//! connections and rules in its tabs.

use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, ElementId, TestAppContext, WindowOptions};

use super::*;

struct Opened {
    window: AnyWindowHandle,
    view: Entity<Traffic>,
    model: Entity<Model>,
    requests: async_channel::Receiver<Request>,
}

fn open(cx: &mut TestAppContext) -> Opened {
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
    let model = cx.new(|_| crate::model::demo());
    let (tx, requests) = async_channel::unbounded();
    let shown = model.clone();
    let (window, view) = cx.update(|cx| {
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| Traffic::new(shown, tx, window, cx))
        })
        .expect("a window")
    });
    cx.run_until_parked();
    Opened {
        window,
        view,
        model,
        requests,
    }
}

impl Opened {
    /// Two looks at the sample's counters, a second apart.
    fn feed(&self, cx: &mut TestAppContext) {
        self.model.update(cx, |m, cx| {
            let t0 = Instant::now();
            let live = std::sync::Arc::make_mut(&mut m.live);
            live.add(crate::model::live::demo(100), t0);
            live.add(crate::model::live::demo(101), t0 + Duration::from_secs(1));
            cx.notify();
        });
        cx.run_until_parked();
    }

    fn shows(&self, id: impl Into<ElementId>, cx: &mut TestAppContext) -> bool {
        let id = id.into();
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            window.try_find(id).is_some()
        })
        .unwrap()
    }

    fn click(&self, id: impl Into<ElementId>, cx: &mut TestAppContext) {
        let id = id.into();
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
}

fn name(s: &str) -> ElementId {
    ElementId::Name(s.to_owned().into())
}

#[gpui_kit::test]
fn filtering_a_way_and_picking_another_host(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    assert!(w.shows("traffic-host", cx));
    assert!(w.shows("traffic-paused", cx));
    w.click(name("way:ACME"), cx);
    assert!(w.shows("show-all", cx));
    w.click("traffic-host", cx);
    w.click(("pick-host", 1_usize), cx);
    assert!(!w.shows("show-all", cx));
    assert!(!w.shows("traffic-paused", cx));
    w.click(("inspect", 0_usize), cx);
    assert!(w.shows("traffic-paused", cx));
    // Undo is refused for now: a press there asks nothing of craked.
    while w.requests.try_recv().is_ok() {}
    w.click("traffic-paused", cx);
    assert!(w.requests.try_recv().is_err());
}

#[gpui_kit::test]
fn a_disconnected_tunnel_says_nothing_of_undo(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    assert!(w.shows("traffic-paused", cx));
    w.model.update(cx, |m, cx| {
        m.tunnels
            .iter_mut()
            // practices-allow types: name of the tunnel in the demo data
            .find(|t| t.name == "acme")
            .unwrap()
            .state = "off".into();
        cx.notify();
    });
    assert!(!w.shows("traffic-paused", cx));
}

#[gpui_kit::test]
fn the_list_ends_where_its_button_does_and_shows_half_a_row_more(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    cx.update(|cx| cx.set_reduce_motion(true));
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        let list = window.find("destinations").bounds();
        let row = window.find(("inspect", 5_usize)).bounds();
        assert!(
            row.top() < list.bottom() && row.bottom() > list.bottom(),
            "the sixth host {row:?} is cut by {list:?}"
        );
        assert_eq!(list.right() - row.right(), px(20.), "the bar's margin");
    })
    .unwrap();
    w.click(name("way:ACME"), cx);
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        let row = window.find(("inspect", 0_usize)).bounds();
        assert_eq!(row.right(), window.find("show-all").bounds().right());
    })
    .unwrap();
}

#[gpui_kit::test]
fn picking_the_last_host_reveals_its_row(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    cx.update(|cx| cx.set_reduce_motion(true));
    w.click("traffic-host", cx);
    cx.update_window(w.window, |_, window, cx| {
        window.press("end", cx);
        window.press("enter", cx);
        window.render_frame(cx);
        let list = window.find("destinations").bounds();
        let row = window.find(("inspect", 9_usize)).bounds();
        assert!(
            row.bottom() <= list.bottom() && row.top() >= list.top(),
            "last destination {row:?} outside {list:?}"
        );
    })
    .unwrap();
}

#[gpui_kit::test]
fn an_open_picker_stays_in_order_while_rates_change(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    w.click("traffic-host", cx);
    w.model.update(cx, |m, cx| {
        let live = std::sync::Arc::make_mut(&mut m.live);
        let mut sample = crate::model::live::demo(150);
        sample
            .connections
            .as_mut()
            .unwrap()
            .last_mut()
            .unwrap()
            .bytes += 1_000_000_000;
        live.add(sample, Instant::now() + Duration::from_secs(50));
        assert_ne!(
            now::right_now(m, Instant::now())[0].to.label(),
            "git.acme.internal:443"
        );
        cx.notify();
    });
    w.click(("pick-host", 0_usize), cx);
    assert!(
        w.shows("traffic-paused", cx),
        "the first option must still be Git"
    );
}

#[gpui_kit::test]
fn trigger_closes_an_open_picker(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    w.click("traffic-host", cx);
    w.click("traffic-host", cx);
    assert!(w.view.read_with(cx, |v, _| v.inspection.picker.is_none()));
}

#[gpui_kit::test]
fn keyboard_picks_and_cancels_without_closing_traffic(cx: &mut TestAppContext) {
    let w = open(cx);
    cx.update(|cx| cx.set_reduce_motion(true));
    w.feed(cx);
    w.click("traffic-host", cx);
    cx.update_window(w.window, |_, window, cx| {
        window.press("down", cx);
        window.press("enter", cx);
    })
    .unwrap();
    assert!(!w.shows("traffic-paused", cx));
    assert!(!w.shows(("pick-host", 0_usize), cx));
    w.click("traffic-host", cx);
    cx.update_window(w.window, |_, window, cx| {
        window.press("home", cx);
        window.press("escape", cx);
    })
    .unwrap();
    assert!(!w.shows("traffic-paused", cx));
    assert!(!w.shows(("pick-host", 0_usize), cx));
}

#[gpui_kit::test]
fn wire_and_history_hit_areas_follow_the_drawing(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        let graph = window.find("graph").bounds();
        let at = graph.origin + gpui_kit::point(px(240.5), px(110.));
        window.simulate_mouse_move(at, cx);
        window.click_at("graph", at - graph.origin, cx);
        window.render_frame(cx);
        let strip = window.find("flow-strip").bounds();
        window.simulate_mouse_move(strip.center(), cx);
    })
    .unwrap();
    assert!(w.shows("show-all", cx));
    let ago = w.view.read_with(cx, |v, _| v.chart_hover.at.unwrap());
    assert!((ago - 2.5).abs() < 0.01);
}

/// While it's open, craked is asked for the counters, and each tunnel for
/// its hosts ("Where things go").
#[gpui_kit::test]
fn opening_asks_for_the_counters_and_the_hosts(cx: &mut TestAppContext) {
    let w = open(cx);
    let tunnels = w.model.read_with(cx, |m, _| m.tunnels.len());
    let mut asked = Vec::new();
    while let Ok(r) = w.requests.try_recv() {
        asked.push(r);
    }
    assert!(matches!(asked.first(), Some(Request::Live)), "{asked:?}");
    let hosts = asked
        .iter()
        .filter(|r| matches!(r, Request::Detail(_)))
        .count();
    assert_eq!(hosts, tunnels, "every tunnel's hosts");
}

/// The graph: each tunnel that's up and direct, each with its busiest
/// destinations; past four, the last line counts the rest.
#[gpui_kit::test]
fn each_way_shows_its_busiest_destinations(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    let up: Vec<String> = w.model.read_with(cx, |m, _| {
        m.tunnels
            .iter()
            .filter(|t| t.state == "connected")
            .map(|t| t.display.clone())
            .collect()
    });
    assert!(!up.is_empty(), "the sample has a tunnel up");
    for label in up.iter().map(String::as_str).chain(["Direct"]) {
        assert!(w.shows(name(&format!("way:{label}")), cx), "{label}");
    }
    assert!(w.shows(name("dest:Direct:teams.example"), cx));
    let ways = w.model.read_with(cx, |m, _| graph::ways(m));
    assert!(ways.iter().all(|w| w.hosts.len() <= graph::HOSTS_PER_WAY));
    let direct = ways.last().unwrap();
    assert!(direct.rate > 0., "direct traffic flows");
}

/// A host Crake sent through a tunnel wears the tick under every name its
/// address goes by (a company's DNS gave argocd and grafana one address;
/// Crake learned it as grafana, and until 0.19.2 argocd's rows had none).
#[gpui_kit::test]
fn the_tick_follows_the_address_not_the_name(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    // The sample's git.acme.internal goes to this address, which Crake
    // learned under another name.
    let git = std::net::IpAddr::from([10, 40, 1, 10]);
    w.model.update(cx, |m, cx| {
        let row = m
            .host_rows
            .values_mut()
            .flatten()
            .find(|r| r.name.as_deref() == Some("git.acme.internal"))
            .expect("git's row");
        row.target = git.to_string();
        row.name = Some("ci.acme.internal".into());
        cx.notify();
    });
    cx.run_until_parked();
    assert!(w.shows(name("tick:ACME:git.acme.internal"), cx));
    let rows = w
        .model
        .read_with(cx, |m, _| now::right_now(m, Instant::now()));
    let row = rows
        .iter()
        .find(|r| r.addresses.iter().any(|at| at.address == git));
    assert!(row.expect("its row").learned, "Right now's way");
}

/// The tabs: the open connections, then every rule Crake has.
#[gpui_kit::test]
fn the_tabs_list_connections_and_rules(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    w.click("traffic-details", cx);
    let rows = w
        .model
        .read_with(cx, |m, _| now::right_now(m, Instant::now()));
    assert_eq!(rows.len(), 10, "the sample's connections");
    assert_eq!(rows[0].to.label(), "git.acme.internal:443", "busiest first");
    // Crake learned it: the row and the graph wear the two-stroke tick; a
    // direct destination gets a dot (design/proposals/audit-2026-10-17.html, 1).
    assert!(rows[0].learned);
    assert!(rows.iter().any(|r| r.to.is_direct() && !r.learned));
    assert!(w.shows(name("tick:ACME:git.acme.internal"), cx));
    assert!(!w.shows(name("tick:Direct:teams.example"), cx));
    // Ordered by the last twenty seconds or so.
    assert!(rows.is_sorted_by(|a, b| a.total.standing_bytes >= b.total.standing_bytes));
    w.click("tab-rules", cx);
    assert!(w.view.read_with(cx, |v, _| v.tab == Tab::Rules));
    w.click("tab-now", cx);
    assert!(w.view.read_with(cx, |v, _| v.tab == Tab::Now));
}

/// Connections nobody has listed aren't "0": the tab has no number until
/// they are (2026-12-01).
#[gpui_kit::test]
fn a_count_nobody_has_isnt_0(cx: &mut TestAppContext) {
    let w = open(cx);
    assert!(!w.shows(("tab-now", 0_usize), cx), "still looking");
    w.model.update(cx, |m, cx| {
        let mut unlisted = crate::model::live::demo(100);
        unlisted.connections = None;
        std::sync::Arc::make_mut(&mut m.live).add(unlisted, Instant::now());
        cx.notify();
    });
    assert!(!w.shows(("tab-now", 0_usize), cx), "they can't be listed");
    w.feed(cx);
    w.click("traffic-details", cx);
    assert!(w.shows(("tab-now", 10_usize), cx));
}

/// A destination's arrow opens its addresses, and closes them; one with a
/// single address has none, only its count.
#[gpui_kit::test]
fn an_arrow_opens_a_destinations_addresses(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    w.click("traffic-details", cx);
    let rows = w
        .model
        .read_with(cx, |m, _| now::right_now(m, Instant::now()));
    let at = |label: &str| rows.iter().position(|r| r.to.label() == label).unwrap();
    let (teams, sftp) = (at("teams.example:443"), at("sftp.nordbank.example:22"));
    assert!(w.shows(("unfold", teams), cx));
    assert!(
        !w.shows(("unfold", sftp), cx),
        "two connections, one address"
    );
    let height = |cx: &mut TestAppContext| {
        cx.update_window(w.window, |_, window, cx| {
            window.render_frame(cx);
            window.find(("now-row", teams)).bounds().size.height
        })
        .unwrap()
    };
    let closed = height(cx);
    cx.update(|cx| cx.set_reduce_motion(false));
    w.click(("unfold", teams), cx);
    height(cx);
    cx.executor().advance_clock(Duration::from_millis(32));
    let opening = height(cx);
    assert!(opening > closed, "its addresses begin to show");
    w.click(("unfold", teams), cx);
    assert!(height(cx) > closed, "reversing must not snap shut");
    cx.executor().advance_clock(Duration::from_secs(1));
    assert_eq!(height(cx), closed);
    cx.update(|cx| cx.set_reduce_motion(true));
    w.click(("unfold", teams), cx);
    assert!(height(cx) > opening, "reduced motion opens fully at once");
    w.click(("unfold", teams), cx);
    assert_eq!(height(cx), closed);
}

/// A destination copies whole on a click (design/proposals/host-full-name.html, A).
#[gpui_kit::test]
fn a_destination_is_copied_whole(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    w.click("traffic-details", cx);
    let rows = w
        .model
        .read_with(cx, |m, _| now::right_now(m, Instant::now()));
    w.click(("dest", 0usize), cx);
    let copied = cx.read_from_clipboard().and_then(|c| c.text());
    assert_eq!(copied.as_deref(), Some(rows[0].to.label().as_str()));
}

/// A destination in the graph copies on a click too, as in the tables.
#[gpui_kit::test]
fn a_destination_in_the_graph_is_copied(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    w.click(name("copy:Direct:teams.example"), cx);
    let copied = cx.read_from_clipboard().and_then(|c| c.text());
    assert_eq!(copied.as_deref(), Some("teams.example"));
}

/// When craked couldn't list the connections, the ways out still show;
/// the table says why it's empty.
#[gpui_kit::test]
fn without_connections_the_ways_still_show(cx: &mut TestAppContext) {
    let w = open(cx);
    w.model.update(cx, |m, cx| {
        let t0 = Instant::now();
        let live = std::sync::Arc::make_mut(&mut m.live);
        let counters = |n: u64| crake_proto::live::Live {
            physical: n * 1000,
            ..Default::default()
        };
        live.add(counters(1), t0);
        live.add(counters(2), t0 + Duration::from_secs(1));
        cx.notify();
    });
    cx.run_until_parked();
    assert!(w.shows(name("way:Direct"), cx));
    assert_eq!(
        w.model.read_with(cx, |m, _| m.live.lists_connections()),
        Some(false)
    );
}

/// The close button and Escape ask the app to close the window.
#[gpui_kit::test]
fn close_asks_the_app(cx: &mut TestAppContext) {
    let w = open(cx);
    let closed = std::rc::Rc::new(std::cell::Cell::new(false));
    let seen = closed.clone();
    cx.update(|cx| {
        cx.subscribe(&w.view, move |_, _: &Close, _| seen.set(true))
            .detach();
    });
    w.click("close", cx);
    assert!(closed.get());
}

/// With macOS's own window buttons: the title starts after them and is
/// level with them, not taller (the user, 2026-10-26: "the buttons should
/// be the topmost thing, or level with it").
#[gpui_kit::test]
fn the_title_is_level_with_the_systems_buttons(cx: &mut TestAppContext) {
    let w = open(cx);
    cx.update(|cx| {
        cx.set_global(crate::chrome::Chrome {
            system_buttons: true,
        })
    });
    let title = cx
        .update_window(w.window, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
            window.find("traffic-title").bounds()
        })
        .unwrap();
    assert!(f32::from(title.origin.x) >= crate::chrome::BUTTONS_WIDTH);
    let middle = f32::from(title.origin.y + title.size.height / 2.);
    let line = crate::chrome::HEADER_HEIGHT / 2. + crate::chrome::CARD_BORDERS / 2.;
    assert!(
        (middle - line).abs() <= 1.,
        "\"Traffic\" is centred at {middle:.1} px, the buttons at {line:.1}"
    );
}

/// A direct connection's bytes so far, as craked lists them.
fn chat(bytes: u64) -> crake_proto::live::Live {
    let c = crake_proto::live::Connection {
        src: "192.0.2.10".parse().unwrap(),
        sport: 40_000,
        dst: "198.51.100.30".parse().unwrap(),
        dport: 443,
        udp: false,
        bytes,
        tunnel: None,
        name: Some("chat.example".into()),
    };
    crake_proto::live::Live {
        physical: bytes,
        tunnels: std::collections::BTreeMap::new(),
        connections: Some(vec![c]),
    }
}

/// Every number reads the same few seconds: a destination never shows more
/// than its way's box. Seen 2026-12-06 by the user: claude.ai at 702 KB/s
/// under a Direct box of 21 KB/s, a while after a burst, as destinations
/// showed the twenty-second average they're ordered by and boxes the
/// last few seconds.
#[test]
fn after_a_burst_a_destination_shows_no_more_than_its_way() {
    let mut live = crate::model::live::LiveTraffic::default();
    let t0 = Instant::now();
    live.add(chat(0), t0);
    // 14 MB in a second, then twelve quiet ones.
    let burst = 14_000_000;
    for second in 1..=13 {
        live.add(chat(burst), t0 + Duration::from_secs(second));
    }
    let mut model = crate::model::Model::default();
    model.live = std::sync::Arc::new(live);
    let ways = graph::ways(&model);
    let direct = ways.last().expect("Direct");
    let shown_bytes: f64 = direct.hosts.iter().map(|d| d.rate).sum();
    assert!(
        shown_bytes <= direct.rate + 1.,
        "Direct {:.0} B/s, its destinations {shown_bytes:.0}",
        direct.rate
    );
    let rows = now::right_now(&model, t0 + Duration::from_secs(13));
    assert!(
        rows[0].total.speed_bytes <= direct.rate + 1.,
        "Right now {:.0} B/s under Direct {:.0}",
        rows[0].total.speed_bytes,
        direct.rate
    );
}

/// The × stood between the total and Pause motion, where every other
/// window has it last (issue 40).
#[gpui_kit::test]
fn the_close_button_is_last_in_the_header(cx: &mut TestAppContext) {
    let w = open(cx);
    w.feed(cx);
    let [pause, details, close] = cx
        .update_window(w.window, |_, window, cx| {
            window.render_frame(cx);
            ["pause-flow", "traffic-details", "close"]
                .map(|id| f32::from(window.find(id).bounds().left()))
        })
        .unwrap();
    assert!(
        pause < details && details < close,
        "Pause motion at {pause}, Details at {details}, the close button at {close}"
    );
}
