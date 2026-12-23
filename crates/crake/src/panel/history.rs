//! A3.1: one selection shared by the shallow hour and its decision rows.
use super::*;
use crate::client::Tunnel;
use crate::units::{MINUTES_PER_HOUR_F, SECS_PER_MINUTE_F};
use crake_proto::TunnelState;
use gpui_kit::FocusHandle;
use jiff::Timestamp;

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Navigation {
    Left,
    Right,
    Down,
    Up,
    Home,
    End,
    Escape,
}

pub(super) struct Inspection {
    pub focus: FocusHandle,
    pub times: [FocusHandle; DECISIONS],
    pub row: Option<Timestamp>,
    pub linked: Vec<Timestamp>,
}

impl Inspection {
    pub fn new(cx: &mut Context<Panel>) -> Self {
        Self {
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            times: std::array::from_fn(|_| cx.focus_handle().tab_index(0).tab_stop(true)),
            row: None,
            linked: Vec::new(),
        }
    }

    pub fn reading(
        &self,
        model: &Model,
        window: &Window,
        chart: &crate::timeline::Hover,
    ) -> crate::timeline::Hover {
        let mut hover = chart.clone();
        let row = if let Some(at) = self.row {
            model
                .decisions(DECISIONS)
                .into_iter()
                .find(|row| row.at() == Some(at))
        } else if chart.at.is_none() {
            self.times
                .iter()
                .position(|f| f.is_focused(window))
                .and_then(|i| model.decisions(DECISIONS).into_iter().nth(i))
        } else {
            None
        };
        if let Some(at) = row.as_ref().and_then(Decision::at) {
            let ago = (Timestamp::now().as_second() - at.as_second()) as f32 / SECS_PER_MINUTE_F;
            hover.at = (0. ..=MINUTES_PER_HOUR_F).contains(&ago).then_some(ago);
            hover.decision = row;
        }
        hover
    }
}

impl Panel {
    pub(super) fn inspect_key(
        &mut self,
        key: &gpui_kit::Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use serde::Deserialize as _;
        use serde::de::value::{Error, StrDeserializer};
        if key.modifiers.platform || key.modifiers.control || key.modifiers.alt {
            return;
        }
        let Ok(direction) = Navigation::deserialize(StrDeserializer::<Error>::new(&key.key)) else {
            return;
        };
        let current = self.chart_hover.at.unwrap_or_default().round();
        let ago = match direction {
            Navigation::Left | Navigation::Down => current + 1.,
            Navigation::Right | Navigation::Up => current - 1.,
            Navigation::Home => MINUTES_PER_HOUR_F,
            Navigation::End => 0.,
            Navigation::Escape => {
                window.focus(&self.focus, cx);
                return;
            }
        };
        self.chart_hover.at = Some(ago.clamp(0., MINUTES_PER_HOUR_F));
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn open_minute(&self) {
        let at = self.history.linked.last().copied().unwrap_or_else(|| {
            let ago = self.chart_hover.at.unwrap_or_default().round();
            Timestamp::now() - jiff::SignedDuration::from_secs((ago * SECS_PER_MINUTE_F) as i64)
        });
        self.send(Request::LogAt(at));
    }
}

pub(super) fn connection_words(model: &Model) -> String {
    if model.reachable == Some(false) {
        return "Service unavailable".into();
    }
    if let Some(t) = model.tunnels.iter().find(|t| crate::model::reconnecting(t)) {
        return format!("{} disconnected", t.display);
    }
    if model.reachable.is_none()
        || model
            .tunnels
            .iter()
            .any(|t| matches!(t.is(), TunnelState::Trouble | TunnelState::Connecting))
    {
        return model.status().into();
    }
    match model
        .tunnels
        .iter()
        .filter(|t| t.is() == TunnelState::Connected)
        .count()
    {
        0 => "All tunnels off".into(),
        1 => "1 tunnel connected".into(),
        n => format!("{n} tunnels connected"),
    }
}

pub(super) fn summary(model: &Model) -> String {
    let connected = model
        .tunnels
        .iter()
        .filter(|t| t.is() == TunnelState::Connected);
    if let Some(t) = connected.clone().find(|t| t.full_tunnel) {
        return format!("All traffic goes through {}. Learning is off.", t.display);
    }
    if let Some(t) = model.tunnels.iter().find(|t| crate::model::reconnecting(t)) {
        let mut others = connected.filter(|t| t.hosts > 0);
        let routes = match (others.next(), others.next()) {
            (None, _) => "No hosts use a tunnel.".into(),
            (Some(one), None) => format!("{} through {}.", host_count(one.hosts), one.display),
            _ => "Other tunnels are still connected.".into(),
        };
        return format!("{routes} {} is unavailable.", t.display);
    }
    if model.tunnels.iter().any(|t| t.is() == TunnelState::Trouble) {
        return "A tunnel stopped. Some hosts may be unreachable.".into();
    }
    match connected.map(|t| u64::from(t.hosts)).sum::<u64>() {
        0 => "Everything goes direct.".into(),
        1 => "1 host uses a tunnel. The rest goes direct.".into(),
        n => format!("{n} hosts use tunnels. The rest goes direct."),
    }
}

pub(super) fn tunnel_words(t: &Tunnel) -> String {
    if crate::model::reconnecting(t) {
        return "Reconnecting".into();
    }
    if t.is() != TunnelState::Connected || t.dns_down || crate::model::machine::waits(t).is_some() {
        return tunnel_state(t);
    }
    if t.full_tunnel {
        return "All traffic".into();
    }
    host_count(t.hosts)
}

fn host_count(hosts: u32) -> String {
    match hosts {
        1 => "1 host".into(),
        n => format!("{n} hosts"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_counts_only_connected_tunnels_and_respects_full_tunnel() {
        let mut model = crate::model::demo();
        assert_eq!(connection_words(&model), "2 tunnels connected");
        assert_eq!(
            summary(&model),
            "7 hosts use tunnels. The rest goes direct."
        );
        for tunnel in &mut model.tunnels {
            tunnel.state = "off".into();
        }
        assert_eq!(summary(&model), "Everything goes direct.");
        let full = model.tunnels.iter().position(|t| t.full_tunnel).unwrap();
        model.tunnels[full].state = "connected".into();
        assert_eq!(connection_words(&model), "1 tunnel connected");
        assert_eq!(
            summary(&model),
            "All traffic goes through Globex. Learning is off."
        );
        assert_eq!(tunnel_words(&model.tunnels[full]), "All traffic");
        model.tunnels[full].state = "connecting".into();
        model.tunnels[full].since = 1;
        assert_eq!(
            summary(&model),
            "No hosts use a tunnel. Globex is unavailable."
        );
    }
}
