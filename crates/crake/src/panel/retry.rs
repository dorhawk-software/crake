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
                let off = tunnel.name.clone();
                let actions = div()
                    .flex()
                    .flex_col()
                    .items_end()
                    .max_w(px(155.))
                    .child(
                        button(
                            ("stop-retry", i),
                            format!("Switch off {}", tunnel.display),
                            t,
                        )
                        .min_h(px(30.))
                        .px(px(10.))
                        .keys()
                        .on_click(cx.listener(move |this, _, _, _| {
                            this.send(Request::Switch(off.clone(), false))
                        }))
                        .test_support(),
                    )
                    .children((!busy).then_some(action))
                    .children(busy.then(|| status(i)));
                let notice = self.retry_notice(i, explanation(tunnel.hosts), actions, cx);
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
        1 => "Crake is retrying. One host is waiting.".into(),
        n => format!("Crake is retrying. {n} hosts are waiting."),
    }
}
