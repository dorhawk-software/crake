//! A tunnel's routing mode, as New tunnel or Edit sets it: "Ask me
//! first", "Only what I list" and "Everything" (a full tunnel).

use std::time::{Duration, Instant};

use super::platform::{answers, look_up, way};
use super::{Up, WAIT};
use crate::client::Command;
use crate::test_app::get;

const GIT: &str = "10.40.1.10";
const WIKI: (&str, &str) = ("wiki.acme.internal", "10.40.1.11");
const UNTOUCHED: &str = "10.40.1.12";
/// The test network's public web server: it answers direct only.
const PUBLIC_WEB: &str = "203.0.113.80";

/// The tunnel's own fields, as Edit gets them.
// practices-allow types: the tunnel's fields as craked's API carries them
fn own_fields(up: &Up) -> std::collections::HashMap<String, String> {
    let mut tunnels = up.app.model.tunnels.iter();
    let tunnel = tunnels.find(|t| t.name == up.name).expect("the tunnel");
    tunnel.own.clone()
}

/// The tunnel's mode changed as Edit changes it (its own fields, sent
/// back with the new mode and list), applied at once.
async fn set_mode(up: &mut Up, mode: &str, list: &str) {
    let name = up.name;
    let mut own = own_fields(up);
    own.insert("mode".into(), mode.into());
    own.insert("list".into(), list.into());
    up.app.send(Command::UpdateTunnel(name.into(), own));
    let (mode, list) = (mode.to_owned(), list.to_owned());
    up.app
        .within(WAIT, "the new mode", |m| {
            m.tunnels.iter().any(|t| {
                t.name == name
                    && t.own.get("mode") == Some(&mode)
                    && t.own.get("list").map(String::as_str).unwrap_or("") == list
            })
        })
        .await;
}

/// What Edit's "Never send through ACME" has, saved: `GIT` or nothing.
async fn leave_out_git(up: &mut Up, on: bool) {
    let own = own_fields(up);
    let except_text = if on { GIT } else { "" };
    let own = own
        .into_iter()
        .chain([("except".to_owned(), except_text.to_owned())])
        .collect();
    up.app.send(Command::UpdateTunnel(up.name.into(), own));
    up.app
        .within(WAIT, "what's left out", |m| {
            // practices-allow types: the tunnel's fields as craked's API carries them
            let saved = m.tunnels.iter().find_map(|t| t.own.get("except"));
            saved.is_some_and(|text| text == except_text)
        })
        .await;
}

/// Until `ip` goes through the tunnel.
async fn until_through(up: &Up, ip: &str) {
    let end = Instant::now() + WAIT;
    while way(ip) != up.device {
        assert!(
            Instant::now() < end,
            "{ip} goes {:?}, not {}",
            way(ip),
            up.device
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// `ip` asked for twice, longer than any probe waits: it never answers.
async fn stays_unanswered(ip: &'static str, why: &str) {
    for _ in 0..2 {
        let tried = tokio::task::spawn_blocking(move || get(ip, Duration::from_secs(6)))
            .await
            .unwrap();
        assert!(tried.is_err(), "{ip} answered: {why}");
    }
}

/// "Ask me first": a host that needs the tunnel isn't sent through it;
/// the panel says it needs the tunnel, and "Send through ACME" sends it.
pub(crate) async fn asking_first_sends_a_host_only_when_told(up: &mut Up) {
    set_mode(up, "ask", "").await;
    stays_unanswered(GIT, "sent through without asking").await;
    let said = format!("{GIT} needs {}.", up.label);
    up.app
        .within(WAIT, "the question", |m| {
            m.log.iter().any(|e| {
                e.message == said && e.kind == crake_proto::LogKind::Asked && e.hosts == [GIT]
            })
        })
        .await;
    assert_ne!(way(GIT), up.device, "{GIT} went through before it was sent");
    // The panel's "Send through ACME".
    up.app
        .send(Command::AddHosts(up.name.into(), vec![GIT.into()]));
    until_through(up, GIT).await;
    // Right after the unanswered tries, Windows' first one through the new
    // route once got no answer (CI, 2026-10-20): said, and asked again.
    let end = Instant::now() + Duration::from_secs(10);
    while !answers(GIT).await {
        assert!(Instant::now() < end, "{GIT} once sent");
        println!("{GIT}: no answer yet through {}, trying again", up.label);
    }
}

/// "Everything" (a full tunnel): ACME's host answers at once, nothing to
/// probe, and the internet goes through the tunnel too, where the test
/// network's public web server doesn't answer (it drops whatever comes
/// through a tunnel, start.sh); back to learning, it answers direct
/// again, and the tunnel stayed up throughout (its gateway direct).
/// Linux only: through Cloudflare a full tunnel would take cloudflared's
/// own connection in too.
pub(crate) async fn everything_goes_through_a_full_tunnel(up: &mut Up) {
    if !cfg!(target_os = "linux") {
        super::not_here("a full tunnel would carry cloudflared's own connection to CI's gateways");
        return;
    }
    let public = PUBLIC_WEB;
    assert!(answers(public).await, "{public} answers direct before");
    set_mode(up, "full", "").await;
    let end = Instant::now() + Duration::from_secs(10);
    while !answers(GIT).await {
        assert!(Instant::now() < end, "{GIT} through the full tunnel");
    }
    stays_unanswered(public, "the internet went around the full tunnel").await;
    set_mode(up, "learn", "").await;
    let end = Instant::now() + Duration::from_secs(10);
    while !answers(public).await {
        assert!(
            Instant::now() < end,
            "{public} direct again after the full tunnel"
        );
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    assert_eq!(
        super::state(&up.app.model, up.name),
        "connected",
        "the tunnel stayed up"
    );
}

/// "Only what I list": a listed host and a listed name go through, by
/// probing and before the first packet; anything else stays direct until
/// it's added by hand (the user's own list: only IT's scope refuses).
pub(crate) async fn only_what_is_listed_goes_through(up: &mut Up) {
    let (wiki, at) = WIKI;
    set_mode(up, "list", &format!("{wiki}\n{GIT}")).await;
    let end = Instant::now() + WAIT;
    while !answers(GIT).await {
        assert!(Instant::now() < end, "{GIT}, listed, never answered");
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    until_through(up, GIT).await;
    let found = look_up(wiki).await;
    assert!(
        found.iter().any(|a| a.to_string() == at),
        "{wiki}: {found:?}"
    );
    assert_eq!(way(at), up.device, "{wiki}, listed");
    stays_unanswered(UNTOUCHED, "it isn't listed").await;
    assert_ne!(
        way(UNTOUCHED),
        up.device,
        "{UNTOUCHED} went through unlisted"
    );
    // Added by hand, it's the user's own choice (only IT's scope refuses).
    up.app.send(Command::Add(up.name.into(), UNTOUCHED.into()));
    until_through(up, UNTOUCHED).await;
    assert!(answers(UNTOUCHED).await, "{UNTOUCHED} added by hand");
}

/// "Never send through ACME" (issue #36): of a listed network, the host left
/// out goes direct at once and the rest goes on through; no longer left
/// out, it's let through again when it's needed.
pub(crate) async fn a_host_left_out_goes_direct(up: &mut Up) {
    let (_, wiki) = WIKI;
    set_mode(up, "list", "10.40.1.0/24").await;
    for ip in [GIT, wiki] {
        answers(ip).await;
        until_through(up, ip).await;
    }
    leave_out_git(up, true).await;
    let end = Instant::now() + AT_ONCE;
    while way(GIT) == up.device {
        assert!(Instant::now() < end, "{GIT}, left out, still goes through");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    stays_unanswered(GIT, "it's left out").await;
    assert_ne!(way(GIT), up.device, "{GIT}, left out, learned again");
    assert_eq!(way(wiki), up.device, "{wiki} isn't left out");
    leave_out_git(up, false).await;
    let end = Instant::now() + WAIT;
    while !answers(GIT).await {
        assert!(Instant::now() < end, "{GIT}, listed again, never answered");
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    until_through(up, GIT).await;
}

/// A name that failed (the system keeps that it doesn't exist) works at
/// once when it's put on the tunnel's list (issue #32: on a Mac it went on
/// failing for minutes). Only a system asking the real public DNS can show
/// it: the test network's gives a failure no lifetime, so nothing keeps it.
pub(crate) async fn a_name_that_failed_is_found_once_listed(up: &mut Up) {
    let (name, at) = super::checks::RESCUED;
    set_mode(up, "list", UNTOUCHED).await;
    let found = look_up(name).await;
    assert!(found.is_empty(), "{name}, unlisted: {found:?}");
    set_mode(up, "list", &format!("{UNTOUCHED}\n{name}")).await;
    // Saved a moment before its routing is rebuilt.
    let end = Instant::now() + AT_ONCE;
    loop {
        let found = look_up(name).await;
        if found.iter().any(|a| a.to_string() == at) {
            break;
        }
        assert!(
            Instant::now() < end,
            "{name}, just listed: {found:?}\n{}\ncraked said:\n{}",
            super::platform::name_diagnosis(name),
            up.said()
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    until_through(up, at).await;
}

/// How soon a name just listed works: well under what the system keeps a
/// failure for (public DNS says 5 minutes or more for this one).
const AT_ONCE: Duration = Duration::from_secs(5);

/// `**.acme.internal` added by hand: a name under it goes through before
/// its first packet though it isn't listed, until it's forgotten.
pub(crate) async fn every_name_under_an_added_one_goes_through(up: &mut Up) {
    let (name, under) = ("git.acme.internal", "**.acme.internal");
    set_mode(up, "list", UNTOUCHED).await;
    look_up(name).await;
    assert_ne!(way(GIT), up.device, "{name} went through unlisted");
    add(up, under).await;
    look_up(name).await;
    until_through(up, GIT).await;
    assert!(answers(GIT).await, "{name}, under {under}");
    forget(up, under).await;
}

/// `g*t.acme.internal` added by hand: a `*` stands for letters of its own
/// part, so git.acme.internal fits it and goes through though it isn't
/// listed, and wiki.acme.internal doesn't.
pub(crate) async fn a_pattern_added_takes_the_names_it_fits(up: &mut Up) {
    let (name, pattern) = ("git.acme.internal", "g*t.acme.internal");
    let (wiki, wiki_at) = WIKI;
    set_mode(up, "list", UNTOUCHED).await;
    add(up, pattern).await;
    look_up(name).await;
    until_through(up, GIT).await;
    assert!(answers(GIT).await, "{name}, fitting {pattern}");
    look_up(wiki).await;
    assert_ne!(way(wiki_at), up.device, "{wiki} doesn't fit {pattern}");
    forget(up, pattern).await;
}

/// Tunnel detail's "Add a host", as the window sends it.
async fn add(up: &mut Up, what: &str) {
    up.app.send(Command::Add(up.name.into(), what.into()));
    up.app
        .until("what was added", |m| {
            m.added.as_ref().is_some_and(|a| a.answer.is_ok())
        })
        .await;
}

/// `what` forgotten: git.acme.internal, which it took, goes direct again.
async fn forget(up: &mut Up, what: &str) {
    up.app.send(Command::Forget(up.name.into(), what.into()));
    let end = Instant::now() + WAIT;
    while way(GIT) == up.device {
        assert!(Instant::now() < end, "{GIT} after forgetting {what}");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}
