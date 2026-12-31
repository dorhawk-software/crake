use super::*;

#[gpui_kit::test]
fn crex_legend_uses_the_original_production_bounds(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        let tall = window.find("crex-tall").bounds();
        let short = window.find("crex-short").bounds();
        assert_eq!((tall.size.width, short.size.width), (px(3.), px(3.)));
        assert_eq!((tall.size.height, short.size.height), (px(11.), px(8.)));
        assert_eq!(tall.bottom(), short.bottom());
        assert_eq!(short.left() - tall.right(), px(2.));
    })
    .unwrap();
}

#[gpui_kit::test]
fn a31_decision_row_opens_once_and_undo_is_unavailable(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    let at = w
        .model
        .read_with(cx, |m, _| m.decisions(1)[0].at().unwrap());
    assert!(matches!(w.click(("decision",0_usize),cx),Request::LogAt(time) if time==at));
    assert!(w.requests.try_recv().is_err());
    assert!(w.shows_element(("paused", 0_usize), cx));
    assert!(!w.shows_element(("act", 0_usize), cx));
}

#[gpui_kit::test]
fn a31_crosshair_inspects_the_legend_plot_and_axis(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    for offset in [2., 43., 82.] {
        cx.update_window(w.window, |_, window, cx| {
            window.render_frame(cx);
            let chart = window.find("hour").bounds();
            // From the right edge, where now is: Windows draws no border around
            // the panel, so its chart is 2 px wider and a fixed place from the
            // left missed the mark there.
            let mark = gpui_kit::point(chart.size.width - px(25.), px(offset));
            window.simulate_mouse_move(chart.origin + mark, cx);
        })
        .unwrap();
        cx.run_until_parked();
        assert!(
            w.shows_element(("linked-history", 0_usize), cx),
            "chart y={offset}"
        );
        cx.update_window(w.window, |_, window, cx| {
            window.hover(("panel-detail", 0_usize), cx)
        })
        .unwrap();
        cx.run_until_parked();
        assert!(!w.shows_element(("linked-history", 0_usize), cx));
    }
}

#[gpui_kit::test]
fn a31_offline_history_has_no_route_to_undo(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    w.model.update(cx, |m, cx| {
        for tunnel in &mut m.tunnels {
            tunnel.state = "off".into();
        }
        cx.notify();
    });
    cx.run_until_parked();
    assert!(w.shows_element(("decision-time", 0_usize), cx));
    assert!(!w.shows_element(("act", 0_usize), cx));
}

#[gpui_kit::test]
fn a31_lost_tunnel_retry_stays_with_its_notice(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    w.model.update(cx, |model, cx| {
        *model = crate::model::demo_moment(model.clone(), "back");
        cx.notify();
    });
    cx.run_until_parked();
    let lost = w.model.read_with(cx, |m, _| m.tunnels[0].name.clone());
    assert!(matches!(w.click(("try-now",0_usize),cx),Request::RetryLost(name) if name.0==lost));
    assert!(!w.shows_element(("try-now", 0_usize), cx));
    assert!(w.shows_element(("retrying", 0_usize), cx));
    assert!(w.requests.try_recv().is_err());
    cx.executor().advance_clock(crate::requests::RECONNECT_WAIT);
    cx.run_until_parked();
    assert!(w.shows_element(("try-now", 0_usize), cx));
}

#[gpui_kit::test]
fn a31_keyboard_focus_highlights_the_same_row_as_hover(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    for _ in 0..3 {
        cx.update_window(w.window, |_, window, cx| {
            window.render_frame(cx);
            window.press("tab", cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
    assert!(w.shows_element(("tunnel-wash", 0_usize), cx));
    cx.update_window(w.window, |_, window, cx| window.press("enter", cx))
        .unwrap();
    cx.run_until_parked();
    assert!(matches!(
        w.requests.try_recv(),
        Ok(Request::OpenDetail(_, None))
    ));
    assert!(w.requests.try_recv().is_err());
}

#[gpui_kit::test]
fn a31_details_wash_includes_the_independent_switch(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        window.hover(("panel-detail", 0_usize), cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        let wash = window.find(("tunnel-wash", 0_usize)).bounds();
        let switch = window.find(("switch", 0_usize)).bounds();
        let detail = window.find(("panel-detail", 0_usize)).bounds();
        assert_eq!(wash.left(), detail.left() - px(8.));
        assert_eq!(wash.right(), switch.right() + px(8.));
        let middle = window.find("panel-middle").bounds();
        assert_eq!(
            middle.right() - wash.right(),
            px(16.),
            "the scrollbar's margin"
        );
        assert_eq!(switch.left() - detail.right(), px(10.));
        assert_eq!(switch.size.height, px(36.));
        assert_eq!(wash.center().y, switch.center().y);
        window.hover(("switch", 0_usize), cx);
    })
    .unwrap();
    cx.run_until_parked();
    assert!(w.shows_element(("switch-outline", 0_usize), cx));
    assert!(!w.shows_element(("tunnel-wash", 0_usize), cx));
    assert!(matches!(
        w.click(("switch", 0_usize), cx),
        Request::Switch(_, false)
    ));
    assert!(w.requests.try_recv().is_err());
}

#[gpui_kit::test]
fn a31_chart_and_footer_match_the_approved_columns(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        let chart = window.find("hour").bounds();
        assert_eq!(chart.size.height, px(86.));
        let foot = window.find("helpdesk").bounds();
        let first = window.find("traffic").bounds();
        assert!((f32::from(first.size.width) * 1.2 - f32::from(foot.size.width)).abs() < 1.);
        assert_eq!(window.find("settings").bounds().size.width, px(32.));
    })
    .unwrap();
}

#[gpui_kit::test]
fn history_links_to_the_log_and_tunnels_open_separately(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    let tunnel_name = w.model.read_with(cx, |m, _| m.tunnels[0].name.clone());
    assert!(
        matches!(w.click(("panel-detail", 0_usize),cx), Request::OpenDetail(name,None) if name==tunnel_name)
    );
    let at = w
        .model
        .read_with(cx, |m, _| m.decisions(1)[0].at().unwrap());
    assert!(matches!(w.click(("decision-time",0_usize),cx), Request::LogAt(time) if time==at));
    cx.update_window(w.window, |_, window, cx| {
        window.render_frame(cx);
        let chart = window.find("hour").bounds();
        let tunnel = window.find(("panel-detail", 0_usize)).bounds();
        let history = window.find(("decision-time", 0_usize)).bounds();
        assert!(chart.size.height < px(100.));
        assert!(chart.bottom() <= tunnel.top() && tunnel.bottom() <= history.top());
        window.hover(("decision-time", 0_usize), cx);
    })
    .unwrap();
    cx.run_until_parked();
    assert!(w.shows_element(("linked-history", 0_usize), cx));
}

#[gpui_kit::test]
fn keyboard_reads_the_hour_then_opens_the_selected_mark(cx: &mut TestAppContext) {
    let w = open(cx, Prefs::default());
    let at = w
        .model
        .read_with(cx, |m, _| m.decisions(1)[0].at().unwrap());
    let mut press = |key: &str| {
        cx.update_window(w.window, |_, window, cx| {
            window.press(key, cx);
        })
        .unwrap();
        cx.run_until_parked();
    };
    press("tab");
    press("tab");
    press("end");
    for _ in 0..3 {
        press("left");
    }
    assert!(
        w.shows_element(("linked-history", 0_usize), cx),
        "the tick three minutes ago"
    );
    cx.update_window(w.window, |_, window, cx| window.press("enter", cx))
        .unwrap();
    cx.run_until_parked();
    assert!(matches!(w.requests.try_recv(),Ok(Request::LogAt(time)) if time==at));
}
