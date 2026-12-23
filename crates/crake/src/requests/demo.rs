//! Tray interactions with the in-memory sample, without craked.
use super::*;
use crake_proto::{LogKind, TunnelState};

pub(super) fn handles(request: &Request) -> bool {
    match request {
        // Other demos exercise the actual sign-in and machine prompts.
        Request::Switch(..) => std::env::var("CRAKE_DEMO").as_deref() == Ok("1"),
        Request::Undo(..) | Request::Redo(..) => true,
        _ => false,
    }
}

pub(super) fn apply(model: &mut crate::model::Model, request: &Request) {
    let (name, hosts, kind) = match request {
        Request::Switch(name, on) => {
            let tunnel = model
                .tunnels
                .iter_mut()
                .find(|t| t.name == *name)
                .expect("a switched demo tunnel");
            let state = if *on {
                TunnelState::Connected
            } else {
                TunnelState::Off
            };
            tunnel.state = state.as_str().into();
            return;
        }
        Request::Undo(name, hosts) => (name, hosts, LogKind::Undone),
        Request::Redo(name, hosts) => (name, hosts, LogKind::Routed),
        _ => return,
    };
    let tunnel = model
        .tunnels
        .iter_mut()
        .find(|t| t.name == *name)
        .expect("a demo decision's tunnel");
    let mut entry = model
        .log
        .iter()
        .rev()
        .find(|e| e.tunnel.as_ref() == Some(name) && e.hosts == *hosts && e.kind == LogKind::Routed)
        .cloned()
        .expect("a demo Undo or Redo has its original route");
    let count = hosts.len() as u32;
    entry.ts = jiff::Timestamp::now().to_string();
    entry.kind = kind;
    if kind == LogKind::Undone {
        tunnel.hosts = tunnel.hosts.saturating_sub(count);
        let host = entry
            .message
            .strip_prefix("Sent ")
            .and_then(|m| m.split_once(" through "))
            .map(|(h, _)| h.to_owned())
            .expect("a routed demo entry reads Sent … through …");
        entry.message = format!("Undid the route for {host}.");
        entry.reason = Some("Crake won’t learn this host again on its own.".into());
    } else {
        tunnel.hosts += count;
        entry.reason = Some("You restored the route.".into());
    }
    entry.race = None;
    model.apply(crate::client::Update::Appended(entry));
}

#[test]
fn sample_switches_and_undo_reverse_without_a_daemon() {
    let mut model = crate::model::demo();
    let entry = model.decisions(1).remove(0).entry;
    let tunnel = entry.tunnel.unwrap();
    let hosts = entry.hosts;
    for on in [false, true] {
        apply(&mut model, &Request::Switch(tunnel.clone(), on));
        let target = model.tunnels.iter().find(|t| t.name == tunnel).unwrap();
        assert_eq!(target.is() == TunnelState::Connected, on);
    }
    let count = model.marks().len();
    apply(&mut model, &Request::Undo(tunnel.clone(), hosts.clone()));
    assert!(model.marks().iter().any(|m| m.undone));
    apply(&mut model, &Request::Redo(tunnel, hosts));
    assert_eq!(model.marks().len(), count);
    assert!(model.marks().iter().all(|m| !m.undone));
}
