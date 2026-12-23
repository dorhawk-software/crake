//! A3.1: only a previously connected tunnel gets a retry action.
use super::*;
use crate::model::reconnecting;

impl Panel {
    pub(super) fn lost_notices(
        &mut self,
        tunnels: &[crate::client::Tunnel],
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        self.retrying
            .retain(|name, _| tunnels.iter().any(|t| t.name == name.0 && reconnecting(t)));
        tunnels
            .iter()
            .enumerate()
            .filter(|(_, t)| reconnecting(t))
            .map(|(i, tunnel)| {
                let name = crate::prefs::TunnelName(tunnel.name.clone());
                let busy = self.retrying.contains_key(&name);
                let action = button(("try-now", i), "Try now", t)
                    .h(px(30.))
                    .px(px(10.))
                    .mt(px(8.))
                    .text_color(t.ink)
                    .keys()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.retry(name.clone(), cx);
                    }))
                    .test_support();
                let notice = div()
                    .mx(px(16.))
                    .mt(px(4.))
                    .mb(px(12.))
                    .rounded(px(8.))
                    .p(px(12.))
                    .bg(t.warning_soft)
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .child(format!("{} lost its connection.", tunnel.display)),
                    )
                    .child(explanation(tunnel.hosts))
                    .children((!busy).then_some(action))
                    .children(busy.then(|| status(i)));
                crate::motion::arrives(("lost-notice", i), notice).into_any_element()
            })
            .collect()
    }

    fn retry(&mut self, name: crate::prefs::TunnelName, cx: &mut Context<Self>) {
        if self.retrying.contains_key(&name) {
            return;
        }
        self.send(Request::RetryLost(name.clone()));
        // Leaving the reconnecting state drops the task. If craked never
        // reports a change, release the button when the request times out.
        self.retrying.insert(
            name.clone(),
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(crate::requests::RECONNECT_WAIT)
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.retrying.remove(&name);
                    cx.notify();
                });
            }),
        );
        cx.notify();
    }
}

fn status(i: usize) -> impl IntoElement {
    div()
        .id(("retrying", i))
        .mt(px(8.))
        .h(px(30.))
        .flex()
        .items_center()
        .text_size(px(13.))
        .child("Reconnecting…")
        .test_support()
}

fn explanation(hosts: u32) -> String {
    match hosts {
        0 => "Crake is trying again.".into(),
        1 => "Its host may be unreachable. Crake is trying again.".into(),
        n => format!("Its {n} hosts may be unreachable. Crake is trying again."),
    }
}
