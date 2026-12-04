//! A tunnel's words beside its name ("Connected · 4 hosts", "Off", …);
//! moved out of model/mod.rs on 2026-12-04, when that file reached its
//! size.

use super::machine;
use crate::client::Tunnel;

/// A tunnel in trouble: why, in a few words, when Crake recognises the
/// reason (design/proposals/trouble-reason.html, option A).
pub fn trouble_words(t: &Tunnel) -> &'static str {
    crake_proto::trouble::label(&t.why).unwrap_or("Couldn\u{2019}t stay connected")
}

/// "Connected · 4 hosts", "Off", ...
/// Coming up again after it lost its gateway (craked keeps `since` across
/// a reconnect), not coming up for the first time.
/// A tunnel through another machine has words of its own (`machine`).
pub fn reconnecting(t: &Tunnel) -> bool {
    if machine::machine(t).is_some() {
        return false;
    }
    t.state == "connecting" && t.since > 0
}

pub fn tunnel_state(t: &Tunnel) -> String {
    machine::waits(t).map_or_else(|| words_for_any_tunnel(t), |w| w.words().into())
}

/// Words for where a tunnel is, the same for every kind.
fn words_for_any_tunnel(t: &Tunnel) -> String {
    match t.state.as_str() {
        "connected" if t.dns_down => "Connected · its DNS doesn\u{2019}t answer".into(),
        "connected" if t.hosts == 1 => "Connected · 1 host".into(),
        "connected" => format!("Connected · {} hosts", t.hosts),
        "connecting" if reconnecting(t) => "Lost the gateway \u{b7} trying again…".into(),
        "connecting" => "Connecting…".into(),
        "trouble" => trouble_words(t).into(),
        _ => "Off".into(),
    }
}
