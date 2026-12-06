//! A real VPN client in a container, signed in from Crake, carrying the
//! tunnel (`scripts/link-e2e-test.sh`, CRAKE_LINK_VPN_CLIENT): the stock
//! openconnect in the client's container, ocserv as the company's gateway
//! on a network of their own (198.51.100.10), the company's server behind
//! it (10.50.1.14, port 8080), which only the VPN reaches. Crake runs the
//! person's command, `openconnect 198.51.100.10`, through its sign-in
//! relay: the client's own questions (trust the certificate, the user,
//! the password) answered one at a time, as the window takes them; the
//! VPN comes up inside, the helper says so, craked connects the tunnel,
//! and a host is learned through it. Switched off, the client ends too.

use super::*;
use crake_proto::TunnelState;

/// The command the person typed in New tunnel.
const TYPED: &str = "openconnect 198.51.100.10";
/// The company's server behind the gateway.
const SERVER: &str = "10.50.1.14";

/// What the person answers openconnect's question, as Crake recognised
/// it from its terminal (openconnect 9 on Ubuntu 26.04, 2026-12-05): all
/// three are recognised, as in the user's walk (client-asks.html).
fn answer(asked: &crate::link::asked::Asked) -> Option<&'static str> {
    use crate::link::asked::Asked;
    match asked {
        // Trust it this time.
        Asked::Certificate => Some("yes"),
        Asked::Username => Some("alice"),
        Asked::Secret(_) => Some("hunter2"),
        _ => None,
    }
}

/// The relay's events, answered as the person would, on a thread of their
/// own: the client holds the VPN in the foreground, so the relay doesn't
/// end while the tunnel is on. What it said last, once it ends.
fn signs_in(
    heard: async_channel::Receiver<crate::signin::Event>,
    replies: async_channel::Sender<crate::signin::Reply>,
) -> std::thread::JoinHandle<(crate::signin::Event, String)> {
    use crate::signin::{Ask, Event as Said, Reply};
    std::thread::spawn(move || {
        let mut last_words = String::new();
        loop {
            let Ok(event) = heard.recv_blocking() else {
                return (Said::Failed("the relay went".into()), last_words);
            };
            let asked = match event {
                Said::Prompt(crate::signin::Prompt {
                    ask: Ask::Client { asked, words, .. },
                    ..
                }) => {
                    last_words = words.since;
                    asked
                }
                Said::Ran | Said::Failed(_) | Said::ClientEnded { .. } => {
                    return (event, last_words);
                }
                _ => continue,
            };
            let Some(text) = answer(&asked) else {
                continue;
            };
            step(&format!("answered {:?}", last_words.lines().last()));
            let _ = replies.send_blocking(Reply::Answer {
                text: text.into(),
                remember: false,
                keep_certificate: false,
            });
        }
    })
}

/// The VPN's device in the client's container is gone within `wait`.
fn vpn_ends(client: &crate::link::ContainerName, wait: Duration) -> bool {
    let end = Instant::now() + wait;
    while Instant::now() < end {
        if !docker(&["exec", &client.0, "ip", "link", "show", "tun0"]) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    false
}

/// ACME is in `state` (craked's word for it) within `wait`.
async fn acme_is(app: &mut App, state: TunnelState, wait: Duration) {
    let word = state.as_str();
    app.within(wait, word, |m| {
        // practices-allow types: the tunnel's name and state as craked's API carries them
        m.tunnels.iter().any(|t| t.name == ACME && t.state == word)
    })
    .await;
}

/// Switched on as the app does it, the helper beside the client, whose VPN
/// isn't up yet: ACME waits for it.
async fn waiting(app: &mut App) -> (std::process::Child, Option<std::process::Child>) {
    acme_is(app, TunnelState::Off, Duration::from_secs(10)).await;
    // practices-allow types: the tunnel's name as craked's API carries it
    let acme = app.model.tunnels.iter().find(|t| t.name == ACME);
    let tunnel = acme.cloned().unwrap();
    let (requests, _asked) = async_channel::unbounded();
    let Started {
        process,
        events,
        ends,
    } = launch(&tunnel, requests).unwrap();
    app.send(Command::OpenLink(ACME.into(), Arc::new(ends)));
    acme_is(app, TunnelState::Connecting, Duration::from_secs(20)).await;
    step("ACME waits for the VPN inside");
    (process, events)
}

/// The person's command run through the relay, answered as asked; the
/// replies' end, and the thread that answers.
fn signing_in(
    client: &crate::link::ContainerName,
) -> (
    async_channel::Sender<crate::signin::Reply>,
    std::thread::JoinHandle<(crate::signin::Event, String)>,
) {
    let command = crake_proto::link::command::Command::read(TYPED)
        .unwrap()
        .unwrap();
    let (said, heard) = async_channel::unbounded();
    let replies = crate::link::relay::Run {
        container: client.clone(),
        command,
        events: said,
    }
    .start(crate::link::docker());
    let relay = signs_in(heard, replies.clone());
    (replies, relay)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_real_vpn_client_in_a_container_signed_in_from_crake_carries_the_tunnel() {
    let (Ok(helper), Ok(client)) = (
        std::env::var("CRAKE_LINK_HELPER"),
        std::env::var("CRAKE_LINK_VPN_CLIENT"),
    ) else {
        eprintln!("skipped: scripts/link-e2e-test.sh runs it");
        return;
    };
    direct_goes_nowhere();
    crate::link::image::ensure_from(Some(helper.into())).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mgr = Manager::new(config(dir.path(), &format!("container:{client}"))).unwrap();
    mgr.init().await.unwrap();
    let mut app = crate::test_app::serve(mgr, dir.path());
    let client = crate::link::ContainerName(client);

    let (process, events) = waiting(&mut app).await;
    let (replies, relay) = signing_in(&client);
    acme_is(&mut app, TunnelState::Connected, Duration::from_secs(60)).await;
    step("the VPN inside is up; ACME connected");

    // Not added: no answer directly, so it's tried through the link after
    // the wait (1 s) and learned; the answer came through the real VPN.
    let learned = answers(SERVER, Duration::from_secs(15)).await;
    assert_eq!(learned.as_deref().ok(), Some(ANSWER), "{learned:?}");
    step("the company's server answered through the VPN");

    // Switched off as the app does it: the relay ended (Relays::end), the
    // helper stopped; the client's process goes with its terminal.
    replies.send_blocking(crate::signin::Reply::Cancel).unwrap();
    let (ended, words) = tokio::task::spawn_blocking(move || relay.join().unwrap())
        .await
        .unwrap();
    let cancelled = format!("{:?}", crate::signin::Event::Failed("Cancelled.".into()));
    assert_eq!(format!("{ended:?}"), cancelled, "it said {words:?}");
    app.send(Command::Disconnect(ACME.into()));
    acme_is(&mut app, TunnelState::Off, Duration::from_secs(10)).await;
    tokio::task::spawn_blocking(move || stop(process, events))
        .await
        .unwrap();
    let gone = tokio::task::spawn_blocking(move || vpn_ends(&client, Duration::from_secs(10)))
        .await
        .unwrap();
    assert!(gone, "the client's VPN outlived the tunnel");
    step("ACME off, the client's VPN ended; the test's end");
}
