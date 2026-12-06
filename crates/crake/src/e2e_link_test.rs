//! A tunnel through another machine with real Docker
//! (`scripts/link-e2e-test.sh`; skipped unless it names the helper, the
//! client and the virtual machine). These tests play the app with the
//! app's own code: one makes the helper's image from the static helper and
//! starts the helper beside the client's container, the other copies the
//! helper over real ssh to a stand-in virtual machine and runs it there;
//! each hands craked its ends over real D-Bus. The client and the machine
//! stand in for a VPN client: their eth0 is on a network of their own
//! where the company's servers answer (10.40.1.14 and 10.40.1.16, port
//! 8080), which this container (no network) reaches only through the link.
//! The machine keeps to the address its default route leaves from, as
//! FortiClient in a VM does (no device of its own).

use std::io::Read;
use std::net::{SocketAddr, TcpStream};
use std::process::Command as Process;
use std::sync::Arc;
use std::time::{Duration, Instant};

use craked::config::{Config, Protocol, TunnelConfig};
use craked::manager::Manager;

use crate::client::Command;
use crate::link::start::{Started, launch, stop};
use crate::model::machine::Event;
use crate::test_app::App;

/// What the company's servers answer.
const ANSWER: &str = "hi from inside\n";
/// The tunnel.
const ACME: &str = "acme";

/// A shell command that must work.
fn sh(cmd: &str) {
    let done = Process::new("sh").arg("-c").arg(cmd).output().unwrap();
    assert!(
        done.status.success(),
        "{cmd}: {}",
        String::from_utf8_lossy(&done.stderr)
    );
}

/// Where a test got to: a test that hangs says after which step (one did
/// after the client's restart, 2026-12-04, for 37 minutes without a word).
fn step(what: &str) {
    eprintln!("  e2e_link: {what}");
}

/// docker, as the person would run it; whether it worked.
fn docker(args: &[&str]) -> bool {
    Process::new("docker")
        .args(args)
        .status()
        .is_ok_and(|s| s.success())
}

fn config(dir: &std::path::Path, gateway: &str) -> Config {
    Config {
        hook_path: "/bin/true".into(),
        hook_socket: dir.join("hook.sock"),
        openconnect: "/bin/false".into(),
        openvpn: "openvpn".into(),
        charon: "charon".into(),
        charon_unit: None,
        log_path: dir.join("log"),
        state_path: dir.join("hosts.json"),
        learned_expiry_days: 7,
        probing: true,
        race_first_syn: false,
        probe_wait_secs: 1,
        dns_check_secs: craked::config::DNS_CHECK_SECS,
        never: vec![],
        use_resolved: false,
        apply_network: true,
        managed_dir: dir.join("managed.d"),
        tunnels: vec![TunnelConfig {
            display_name: Some("ACME".into()),
            ..TunnelConfig::new(ACME, gateway, Protocol::Link)
        }],
    }
}

/// What a company server says to a connection from here, or why nothing.
fn ask(host: &str, within: Duration) -> std::io::Result<String> {
    let at: SocketAddr = format!("{host}:8080").parse().unwrap();
    let mut conn = TcpStream::connect_timeout(&at, within)?;
    conn.set_read_timeout(Some(within))?;
    let mut said = String::new();
    conn.read_to_string(&mut said)?;
    Ok(said)
}

/// `host` answers from inside within `wait`, asked again until then.
async fn answers(host: &'static str, wait: Duration) -> std::io::Result<String> {
    tokio::task::spawn_blocking(move || {
        let end = Instant::now() + wait;
        loop {
            let said = ask(host, Duration::from_secs(2));
            if said.as_deref().ok() == Some(ANSWER) || Instant::now() > end {
                return said;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    })
    .await
    .unwrap()
}

/// Switched on as the app does it: the helper started beside the client,
/// craked given its ends; connected.
async fn switched_on(
    app: &mut App,
    requests: &async_channel::Sender<crate::Request>,
) -> (std::process::Child, Option<std::process::Child>) {
    let tunnel = app
        .model
        .tunnels
        .iter()
        .find(|t| t.name == ACME)
        .cloned()
        .unwrap();
    let Started {
        process,
        events,
        ends,
    } = launch(&tunnel, requests.clone()).unwrap();
    app.send(Command::OpenLink(ACME.into(), Arc::new(ends)));
    app.within(Duration::from_secs(20), "ACME connected", |m| {
        m.tunnels
            .iter()
            .any(|t| t.name == ACME && t.state == "connected")
    })
    .await;
    (process, events)
}

/// Switched off as the app does it: craked lets go, the helper ends.
async fn switched_off(
    app: &mut App,
    process: std::process::Child,
    events: Option<std::process::Child>,
) {
    app.send(Command::Disconnect(ACME.into()));
    app.within(Duration::from_secs(10), "ACME off", |m| {
        m.tunnels.iter().any(|t| t.name == ACME && t.state == "off")
    })
    .await;
    tokio::task::spawn_blocking(move || stop(process, events))
        .await
        .unwrap();
}

/// Direct goes nowhere: a default route into a device that drops all.
/// Once per run of the tests: both tests set it.
fn direct_goes_nowhere() {
    sh("ip link show uplink >/dev/null 2>&1 || { \
        ip link set lo up; ip link add uplink type dummy; ip link set uplink up; \
        ip addr add 192.168.0.242/24 dev uplink; ip route add default via 192.168.0.1 dev uplink; }");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tunnel_through_a_container_reaches_what_only_it_reaches() {
    let (Ok(helper), Ok(client)) = (
        std::env::var("CRAKE_LINK_HELPER"),
        std::env::var("CRAKE_LINK_CLIENT"),
    ) else {
        eprintln!("skipped: scripts/link-e2e-test.sh runs it");
        return;
    };
    direct_goes_nowhere();

    // The image, made from the static helper as the first switch-on does.
    let image = crate::link::image();
    docker(&["rmi", "-f", &image]);
    crate::link::image::ensure_from(Some(helper.into())).unwrap();
    assert!(
        docker(&["image", "inspect", "--format", "{{.Id}}", &image]),
        "{image} wasn't made"
    );

    let dir = tempfile::tempdir().unwrap();
    let gateway = format!("container:{client}/eth0");
    let mgr = Manager::new(config(dir.path(), &gateway)).unwrap();
    mgr.init().await.unwrap();
    let mut app = crate::test_app::serve(mgr, dir.path());
    app.until("ACME", |m| m.tunnels.iter().any(|t| t.name == ACME))
        .await;
    // The client stopped: switching on starts it.
    assert!(docker(&["stop", "--time", "1", &client]));
    step("the client stopped");
    let (requests, asked) = async_channel::unbounded();
    let (helper, events) = switched_on(&mut app, &requests).await;
    step("ACME on");
    assert!(events.is_some(), "a container's client is followed");

    // Added by hand: reached through the client at once.
    app.send(Command::AddHosts(ACME.into(), vec!["10.40.1.14".into()]));
    let pinned = answers("10.40.1.14", Duration::from_secs(5)).await;
    assert_eq!(pinned.as_deref().ok(), Some(ANSWER), "{pinned:?}");
    // Not added: no answer directly, so it's tried through the link after
    // the wait (1 s) and learned.
    let learned = answers("10.40.1.16", Duration::from_secs(15)).await;
    assert_eq!(learned.as_deref().ok(), Some(ANSWER), "{learned:?}");
    step("both hosts answered");

    // The client restarts: the app hears it stop, then start (which
    // switches ACME off and on).
    assert!(docker(&["restart", "--time", "1", &client]));
    step("the client restarted");
    for said in [Event::Stopped, Event::Started] {
        let heard = tokio::time::timeout(Duration::from_secs(20), asked.recv()).await;
        assert!(
            matches!(&heard, Ok(Ok(crate::Request::Machine(t, e))) if t == ACME && *e == said),
            "the client's restart wasn't heard ({said:?}): {heard:?}"
        );
    }
    step("the restart heard");
    switched_off(&mut app, helper, events).await;
    step("ACME off");
    let (helper, events) = switched_on(&mut app, &requests).await;
    step("ACME on again");
    let again = answers("10.40.1.14", Duration::from_secs(10)).await;
    assert_eq!(
        again.as_deref().ok(),
        Some(ANSWER),
        "after the restart: {again:?}"
    );

    switched_off(&mut app, helper, events).await;
    assert_eq!(app.state(ACME).as_deref(), Some("off"));
    // A hang after this is the runtime's end (run 47547346530 hung after
    // "ACME on again", with no step after it: link::Alive).
    step("ACME off again; the test's end");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tunnel_through_a_machine_over_ssh_reaches_what_only_it_reaches() {
    let Ok(vm) = std::env::var("CRAKE_LINK_VM") else {
        eprintln!("skipped: scripts/link-e2e-test.sh runs it");
        return;
    };
    direct_goes_nowhere();
    let copied = format!(
        "/root/.cache/crake-link/crake-link-{}",
        env!("CARGO_PKG_VERSION")
    );
    assert!(
        !docker(&["exec", &vm, "test", "-e", &copied]),
        "the machine already had the helper"
    );

    let dir = tempfile::tempdir().unwrap();
    // `acme-vm` is the machine as the person's ssh config names it.
    let mgr = Manager::new(config(dir.path(), "ssh:acme-vm")).unwrap();
    mgr.init().await.unwrap();
    let mut app = crate::test_app::serve(mgr, dir.path());
    app.until("ACME", |m| m.tunnels.iter().any(|t| t.name == ACME))
        .await;
    let (requests, _asked) = async_channel::unbounded();
    let (ssh, events) = switched_on(&mut app, &requests).await;
    step("ACME on, over ssh");
    assert!(events.is_none(), "nothing follows a machine's restarts");
    assert!(
        docker(&["exec", &vm, "test", "-x", &copied]),
        "the helper wasn't copied to {copied}"
    );

    app.send(Command::AddHosts(ACME.into(), vec!["10.40.1.14".into()]));
    let pinned = answers("10.40.1.14", Duration::from_secs(5)).await;
    assert_eq!(pinned.as_deref().ok(), Some(ANSWER), "{pinned:?}");
    let learned = answers("10.40.1.16", Duration::from_secs(15)).await;
    assert_eq!(learned.as_deref().ok(), Some(ANSWER), "{learned:?}");

    step("both hosts answered");

    // Off: ssh ends, and so does the helper on the machine.
    switched_off(&mut app, ssh, events).await;
    step("ACME off");
    let end = Instant::now() + Duration::from_secs(10);
    while docker(&["exec", &vm, "pgrep", "-f", "crake-link-"]) && Instant::now() < end {
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    assert!(
        !docker(&["exec", &vm, "pgrep", "-f", "crake-link-"]),
        "the helper outlived its link on the machine"
    );

    // On again: the helper copied before is used as it is.
    let (ssh, events) = switched_on(&mut app, &requests).await;
    step("ACME on again, over ssh");
    let again = answers("10.40.1.14", Duration::from_secs(10)).await;
    assert_eq!(again.as_deref().ok(), Some(ANSWER), "again: {again:?}");
    switched_off(&mut app, ssh, events).await;
    // A hang after this is the test's runtime ending (run 47344128547 hung
    // after "ACME off", its last step then: not-now.md).
    step("ACME off again; the test's end");
}

/// What the person answers the stand-in client's question.
fn answer(asks_secret: bool, words: &str) -> Option<&'static str> {
    if asks_secret {
        Some("example1")
    } else if words.ends_with("User: ") {
        Some("jana")
    } else {
        words.ends_with("Go on? ").then_some("y")
    }
}

/// A container's client signed in from Crake (decided I), against real
/// Docker: `docker exec -it` on the app's own pseudo-terminal, what the
/// client says read as its terminal shows it, the answers typed in, the
/// password not echoed back.
#[test]
fn a_container_s_client_is_signed_in_through_a_terminal() {
    use crate::link::relay::Run;
    use crate::signin::{Ask, Event as Said, Reply};
    let Ok(client) = std::env::var("CRAKE_LINK_CLIENT") else {
        eprintln!("skipped: scripts/link-e2e-test.sh runs it");
        return;
    };
    assert!(docker(&["start", &client]));
    let typed = r#"sh -c 'echo "Nordbank remote access"; printf "User: "; read u; stty -echo; printf "Password: "; read p; stty echo; echo; [ "$p" = example1 ] && echo "Hello $u"; printf "Go on? "; read more'"#;
    let command = crake_proto::link::command::Command::read(typed)
        .unwrap()
        .unwrap();
    let (events, heard) = async_channel::unbounded();
    let replies = Run {
        container: crate::link::ContainerName(client),
        command,
        events,
    }
    .start(crate::link::docker());
    let mut last_words = String::new();
    // What it said up to the last answer, the line answered last.
    let mut said_before = String::new();
    let ended = loop {
        let event = heard
            .recv_blocking()
            .expect("the relay ended without a word");
        let asks_secret = match event {
            Said::Prompt(crate::signin::Prompt {
                ask: Ask::Client { asked, words, .. },
                ..
            }) => {
                last_words = words.since;
                said_before = words.before;
                asked.secret()
            }
            Said::Ran | Said::Failed(_) => break event,
            _ => continue,
        };
        // Said more, but asked nothing yet: nothing to answer.
        let Some(text) = answer(asks_secret, &last_words) else {
            continue;
        };
        replies
            .send_blocking(Reply::Answer {
                text: text.into(),
                remember: false,
                keep_certificate: false,
            })
            .unwrap();
    };
    assert!(
        matches!(ended, Said::Ran),
        "{ended:?}; it said {last_words:?}"
    );
    // Since the last answer, then up to it, the password's line empty:
    // it wasn't echoed back. Until 2026-12-06 one text, all of it, which
    // the window's box (client-words.html, B) split in two.
    assert_eq!(last_words, "Hello jana\nGo on? ");
    assert!(
        said_before.ends_with("User: jana\nPassword: "),
        "{said_before:?}"
    );
}

/// A client that signs in through a browser, as the trial of 2026-12-01
/// found them: it listens on a port of its own at 127.0.0.1, opens the
/// sign-in page with xdg-open (the page names where its answer goes),
/// and waits for that answer.
const SIGNS_IN_IN_A_BROWSER: &str = r#"#!/usr/bin/env python3
import socket, subprocess
s = socket.socket()
s.bind(("127.0.0.1", 0))
s.listen(1)
port = s.getsockname()[1]
print("Nordbank single sign-on", flush=True)
subprocess.run(["xdg-open", f"https://login.nordbank.example/sso?to=http://127.0.0.1:{port}/"], check=True)
print("Waiting for the browser", flush=True)
c, _ = s.accept()
asked = c.recv(4096).decode().split("\r\n")[0]
c.sendall(b"HTTP/1.0 200 OK\r\n\r\nSigned in. You can close this tab.")
c.close()
print("Signed in: " + asked, flush=True)
"#;

/// The client that signs in through a browser, put in `client` as nbvpn.
fn put_client(client: &str) {
    use std::io::Write;
    step("the client put in its container as nbvpn");
    let mut put = crate::link::docker()
        .args(["exec", "-i", client, "sh", "-c"])
        .arg("cat > /usr/local/bin/nbvpn && chmod 755 /usr/local/bin/nbvpn")
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    put.stdin
        .take()
        .unwrap()
        .write_all(SIGNS_IN_IN_A_BROWSER.as_bytes())
        .unwrap();
    assert!(put.wait().unwrap().success());
}

/// The browser here: the page's answer sent where the page said, and
/// what came back.
fn browser_answers(page: &str) -> String {
    use std::io::{Read, Write};
    let port: u16 = page
        .split_once("127.0.0.1:")
        .and_then(|(_, rest)| rest.split('/').next())
        .and_then(|port| port.parse().ok())
        .unwrap_or_else(|| panic!("no answer's port in {page}"));
    let mut conn = std::net::TcpStream::connect(("127.0.0.1", port)).expect("Crake listens here");
    conn.write_all(b"GET /?code=a1 HTTP/1.0\r\n\r\n").unwrap();
    conn.shutdown(std::net::Shutdown::Write).unwrap();
    let mut answer = String::new();
    conn.read_to_string(&mut answer).unwrap();
    answer
}

/// A container's client that signs in through the person's browser (K's
/// "tab"), against real Docker: Crake's stand-in placed as its xdg-open,
/// the page passed to the window, and the page's answer, sent to this
/// computer's 127.0.0.1, carried to the client's port in its container.
#[test]
fn a_container_s_client_signs_in_through_the_person_s_browser() {
    use crate::link::relay::Run;
    use crate::signin::Event as Said;
    let Ok(client) = std::env::var("CRAKE_LINK_CLIENT") else {
        eprintln!("skipped: scripts/link-e2e-test.sh runs it");
        return;
    };
    assert!(docker(&["start", &client]));
    put_client(&client);
    let command = crake_proto::link::command::Command::read("nbvpn connect")
        .unwrap()
        .unwrap();
    let (events, heard) = async_channel::unbounded();
    let _replies = Run {
        container: crate::link::ContainerName(client.clone()),
        command,
        events,
    }
    .start(crate::link::docker());
    let mut answered = None;
    let ended = loop {
        match heard
            .recv_blocking()
            .expect("the relay ended without a word")
        {
            Said::Page { page, .. } => {
                step("the page opened; the browser answers it");
                let page = page.address();
                assert!(
                    page.starts_with("https://login.nordbank.example/sso?to=http://127.0.0.1:"),
                    "{page}"
                );
                answered = Some(browser_answers(page));
            }
            event @ (Said::Ran | Said::Failed(_) | Said::ClientEnded { .. }) => break event,
            // Before the page, its greeting may read as a question for a
            // moment; once the page is open, it waits for the browser.
            Said::Prompt(asked) if answered.is_some() => {
                panic!("the client waits for the browser, yet: {asked:?}")
            }
            _ => {}
        }
    };
    assert!(matches!(ended, Said::Ran), "{ended:?}");
    assert!(
        !docker(&["exec", &client, "test", "-e", "/tmp/crake-sign-in"]),
        "Crake's copies stayed in the container"
    );
    let answered = answered.expect("the client opened no page");
    assert!(
        answered.ends_with("Signed in. You can close this tab."),
        "{answered}"
    );
}

/// A real VPN client in the container.
mod vpn;
