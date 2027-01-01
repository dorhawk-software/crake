//! The app and craked together, over real D-Bus: craked's manager serves its
//! API on a private socket (as `--dev` does), and the app's own client
//! (`client.rs`) drives it, its updates applied to the app's model. What
//! crosses the wire is checked from the app's side: requests become D-Bus
//! calls, craked's signals become model changes.
//!
//! Tunnels come up through OpenVPN 3's attach (no openconnect needed); the
//! openconnect path is covered by craked's lifecycle tests.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crake_proto::check::{Found, Way, When};
use craked::config::{Config, Protocol, TunnelConfig};
use craked::manager::Manager;

use crate::client::{Command, Update};
use crate::model::RowKind;
use crate::test_app::App;

fn config(dir: &std::path::Path) -> Config {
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
        probing: false,
        race_first_syn: false,
        probe_wait_secs: 3,
        dns_check_secs: craked::config::DNS_CHECK_SECS,
        never: vec![],
        use_resolved: false,
        apply_network: false,
        managed_dir: dir.join("managed.d"),
        tunnels: vec![TunnelConfig {
            name: "acme".into(),
            display_name: Some("ACME".into()),
            gateway: "vpn.acme.example".into(),
            protocol: Protocol::Anyconnect,
            user: None,
            passwd_file: None,
            dns_domains: vec![],
            auth_args: vec![],
            extra_args: vec![],
            profile: None,
            gateway_key_file: None,
            gateway_id: None,
            managed: None,
            own: None,
        }],
    }
}

async fn start(dir: &std::path::Path) -> App {
    let mgr = Manager::new(config(dir)).unwrap();
    mgr.init().await.unwrap();
    serve(mgr, dir)
}

/// craked serving on a private socket in `dir`, and the app's client
/// connected to it.
pub(crate) fn serve(mgr: std::sync::Arc<Manager>, dir: &std::path::Path) -> App {
    crate::test_app::serve(mgr, dir)
}

fn fields(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_app_and_craked_work_together_over_dbus() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = start(dir.path()).await;

    // Reached, with craked's tunnels and settings.
    app.until("craked reached, with ACME", |m| {
        m.reachable == Some(true) && m.tunnels.iter().any(|t| t.name == "acme")
    })
    .await;
    assert_eq!(app.state("acme").as_deref(), Some("off"));
    app.until("the settings", |m| !m.settings.is_empty()).await;

    // New tunnel's "Add and connect": an OpenVPN 3 profile.
    app.send(Command::AddTunnel(fields(&[
        ("display_name", "Initech"),
        ("gateway", "initech"),
        ("protocol", "openvpn3"),
    ])));
    app.until("Initech added", |m| {
        m.tunnels.iter().any(|t| t.name == "initech")
    })
    .await;
    let initech = app
        .model
        .tunnels
        .iter()
        .find(|t| t.name == "initech")
        .unwrap();
    assert_eq!(
        initech.source, "app",
        "added in the app: the app may change it"
    );
    assert_eq!(initech.protocol, "openvpn3");

    // Its session connects; craked routes through its device.
    app.send(Command::Attach(
        "initech".into(),
        fields(&[
            ("device", "tun0"),
            ("dns", "10.8.0.1"),
            ("domains", "initech.internal"),
            ("transport", "udp"),
        ]),
    ));
    app.until("Initech connected", |m| {
        m.tunnels
            .iter()
            .any(|t| t.name == "initech" && t.state == "connected" && t.transport == "UDP")
    })
    .await;
    app.until("its up line in the log", |m| {
        m.log
            .iter()
            .any(|e| e.message.starts_with("Initech is up."))
    })
    .await;

    // "Copy for helpdesk" carries craked's view of the computer: what a
    // helpdesk would otherwise ask the user to look up by hand.
    app.until("craked's view in the helpdesk copy", |m| {
        let copy = m.helpdesk(false);
        copy.contains("Crake's view of this computer")
            && copy.contains("Initech: tun0")
            && copy.contains("10.8.0.1")
    })
    .await;

    // A host sent through it from tunnel detail's "Add a host".
    app.send(Command::AddHosts(
        "initech".into(),
        vec!["10.81.1.4".into()],
    ));
    app.until("the decision in the log", |m| {
        m.log
            .iter()
            .any(|e| e.message == "Sent 10.81.1.4 through Initech.")
    })
    .await;
    assert!(app.logged("Sent 10.81.1.4 through Initech."));

    // Tunnel detail's host list: the host, and how it was learned.
    app.send(Command::Hosts("initech".into()));
    app.until("the host list", |m| m.host_rows.contains_key("initech"))
        .await;
    let rows = &app.model.host_rows["initech"];
    let row = rows.iter().find(|r| r.target == "10.81.1.4").unwrap();
    assert_eq!(row.kind, crate::model::RowKind::Learned);
    assert_eq!(row.learned.as_ref().map(|l| l.1.as_str()), Some("you"));

    // Tunnel detail's "Forget all…": what was learned goes, and the list
    // comes back without it.
    app.send(Command::ForgetLearned("initech".into()));
    app.until("forgotten in the log", |m| {
        m.log
            .iter()
            .any(|e| e.message == "Forgot the 1 host Crake learned for Initech.")
    })
    .await;
    app.send(Command::Hosts("initech".into()));
    app.until("an empty host list", |m| {
        m.host_rows
            .get("initech")
            .is_some_and(|rows| rows.iter().all(|r| r.target != "10.81.1.4"))
    })
    .await;

    short_name(&mut app).await;
    added(&mut app).await;

    // The Traffic window's counters: two looks give rates; this craked
    // stands in for routing, so it lists no connections (it says so).
    checked(&app).await;
    app.send(Command::Live);
    app.send(Command::Live);
    app.until("the Traffic window's rates", |m| m.live.rates.is_some())
        .await;
    assert_eq!(app.model.live.lists_connections(), Some(false));

    // A report (Settings → Diagnostics → "Save report…"): craked's tunnels, its
    // decisions and its side of the computer; this craked changes nothing,
    // so it tries nothing and shows no system parts, but says how it's set
    // and what hiding keeps.
    let report = crate::report::gather_from(Some(dir.path().join("crake.sock"))).await;
    let computer = report.computer.expect("craked's side of the computer");
    assert!(computer.checks.is_empty());
    let [set] = &computer.parts[..] else {
        panic!("how Crake is set, alone: {:?}", computer.parts);
    };
    for line in [
        "Find unknown names through your tunnels: on",
        "ACME: learns as it goes",
    ] {
        assert!(set.lines.iter().any(|l| l == line), "{line}: {set:?}");
    }
    assert!(
        computer.keep.iter().any(|k| k == "127.53.0.1"),
        "{:?}",
        computer.keep
    );
    assert!(
        report.tunnels.iter().any(|t| t.starts_with("ACME")),
        "{:?}",
        report.tunnels
    );
    assert!(!report.decisions.is_empty(), "today's decisions");
    assert_eq!(report.service, env!("CARGO_PKG_VERSION"));

    // A setting changed in Settings comes back changed.
    app.send(Command::SetSetting("probe_wait_secs".into(), "2".into()));
    app.until("the new wait", |m| m.setting("probe_wait_secs") == "2")
        .await;

    refused(&mut app).await;
    linked(&mut app).await;

    // The session ends; then the tunnel is removed.
    app.send(Command::Detach("initech".into(), String::new()));
    app.until("Initech off", |m| {
        m.tunnels
            .iter()
            .any(|t| t.name == "initech" && t.state == "off")
    })
    .await;
    app.until("switched off in the log", |m| {
        m.log.iter().any(|e| e.message == "Switched Initech off.")
    })
    .await;

    // Up again, then its session expires: the app learns why, and the
    // panel says it.
    app.send(Command::Attach(
        "initech".into(),
        fields(&[("device", "tun0"), ("dns", "10.8.0.1")]),
    ));
    app.until("Initech connected again", |m| {
        m.tunnels
            .iter()
            .any(|t| t.name == "initech" && t.state == "connected")
    })
    .await;
    let expired = format!(
        "{}: the server ends sessions after a while. {}",
        crake_proto::trouble::EXPIRED,
        crake_proto::trouble::SIGN_IN_AGAIN
    );
    let words = crake_proto::trouble::label(&expired).expect("its words");
    app.send(Command::Detach("initech".into(), expired));
    app.until("Initech's session expired", |m| {
        m.tunnels
            .iter()
            .any(|t| crate::model::tunnel_state(t) == words)
    })
    .await;
    // Seen, in the panel: plain Off, nothing logged, and the reason kept
    // for tunnel detail.
    app.until("why it stopped, logged", |m| {
        m.log
            .iter()
            .any(|e| e.message == "Initech stopped unexpectedly.")
    })
    .await;
    let lines = app.model.log.len();
    app.send(Command::DismissTrouble("initech".into()));
    app.until("Initech dismissed", |m| {
        m.tunnels.iter().any(|t| {
            t.name == "initech" && t.state == "off" && t.why.contains("the server ends sessions")
        })
    })
    .await;
    app.settle(std::time::Duration::from_millis(300)).await;
    assert_eq!(app.model.log.len(), lines, "nothing logged");
    // An OpenVPN 3 session's process that outlived its session: said in
    // the log, under its tunnel, with how to stop it.
    app.send(Command::LeftRunning(
        "initech".into(),
        "initech".into(),
        4242,
    ));
    app.until("the leftover process, logged", |m| {
        m.log.iter().any(|e| {
            e.is_left_running()
                && e.tunnel.as_deref() == Some("initech")
                && e.reason
                    .as_deref()
                    .is_some_and(|r| r.ends_with("sudo kill -9 4242"))
        })
    })
    .await;
    app.send(Command::RemoveTunnel("initech".into()));
    app.until("Initech gone", |m| {
        !m.tunnels.iter().any(|t| t.name == "initech")
    })
    .await;
    assert_eq!(
        app.state("acme").as_deref(),
        Some("off"),
        "ACME untouched throughout"
    );
}

/// "Check a host": what came of it, and what craked won't check.
async fn checked(app: &App) {
    let ask = |text: String| {
        let (reply, answer) = async_channel::bounded(1);
        app.send(Command::Check(text, reply));
        async move { answer.recv().await.expect("craked's answer") }
    };
    let here = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let host_text = here.local_addr().unwrap().to_string();
    let check = ask(host_text).await.expect("an address is checked");
    assert_eq!(check.found, Found::Goes(Way::Direct, When::Now));
    let why = ask("expert".into()).await.unwrap_err();
    assert!(why.message.contains("is a short name"), "{}", why.message);
}

/// Something craked refuses comes back as its own sentence.
async fn refused(app: &mut App) {
    app.send(Command::AddHosts("nosuch".into(), vec!["10.81.1.5".into()]));
    let end = Instant::now() + Duration::from_secs(5);
    let refused = loop {
        match tokio::time::timeout(end - Instant::now(), app.updates.recv()).await {
            Ok(Ok(Update::Failed(text))) => break text,
            Ok(Ok(u)) => {
                app.model.apply(u);
            }
            _ => panic!("no refusal came back"),
        }
    };
    assert!(!refused.is_empty());
}

/// Tunnel detail's "Add": a name is kept, a row of its own, until it's
/// forgotten; what can't be taken comes back as craked's sentence, its
/// example made with the tunnel's own domain.
async fn added(app: &mut App) {
    let name = "dev.nordbank.example";
    for (text, answer) in [
        (" Dev.Nordbank.example", Ok(name.to_owned())),
        (name, Err(format!("{name} already goes through Initech."))),
        (
            "*ppt*",
            Err(
                "*ppt* needs a company\u{2019}s own domain after it, like *ppt*.initech.internal."
                    .to_owned(),
            ),
        ),
    ] {
        app.model.added = None;
        app.send(Command::Add("initech".into(), text.into()));
        app.until("the answer", |m| m.added.is_some()).await;
        let added = app.model.added.clone().unwrap();
        assert_eq!(added.answer, answer);
    }
    app.send(Command::Hosts("initech".into()));
    app.until("its row", |m| {
        m.host_rows
            .values()
            .flatten()
            .any(|r| r.kind == RowKind::Added && r.addresses == Some(0) && r.learned.is_some())
    })
    .await;
    app.send(Command::Forget("initech".into(), name.into()));
    app.until("forgotten in the log", |m| {
        m.log
            .iter()
            .any(|e| e.message == format!("Stopped sending {name} through Initech."))
    })
    .await;
}

/// A short name: "Use Initech's" in the panel, the name in tunnel detail's
/// Short names, then its Forget.
async fn short_name(app: &mut App) {
    app.send(Command::UseShortName(
        "initech".into(),
        "expert".into(),
        "expert.corp.initech.internal".into(),
    ));
    app.until("the choice in the log", |m| {
        m.log
            .iter()
            .any(|e| e.message == "expert is expert.corp.initech.internal now.")
    })
    .await;
    app.send(Command::Hosts("initech".into()));
    app.until("the short name listed", |m| {
        m.host_rows.get("initech").is_some_and(|rows| {
            rows.iter().any(|r| {
                r.kind == crate::model::RowKind::Short
                    && r.target == "expert"
                    && r.name.as_deref() == Some("expert.corp.initech.internal")
            })
        })
    })
    .await;
    app.send(Command::Forget("initech".into(), "expert".into()));
    app.until("forgotten", |m| {
        m.log.iter().any(|e| e.message == "Forgot expert.")
    })
    .await;
}

/// The tunnel through another machine the wire test adds.
const GLOBEX: &str = "globex";

/// Globex in the app's model, once added.
fn globex(tunnels: &[crate::client::Tunnel]) -> Option<&crate::client::Tunnel> {
    // practices-allow types: the tunnel's name as craked's API carries it
    tunnels.iter().find(|t| t.name == GLOBEX)
}

/// The ends the app passes for a link (the stream, docker's stderr with
/// `message` on it), and the helper's end of the stream.
fn link_ends(message: &str) -> (crate::client::LinkEnds, tokio::net::UnixStream) {
    use std::io::Write;
    let (craked_end, helper_end) = std::os::unix::net::UnixStream::pair().unwrap();
    helper_end.set_nonblocking(true).unwrap();
    let (docker_said, mut docker_says) = std::io::pipe().unwrap();
    docker_says.write_all(message.as_bytes()).unwrap();
    let ends = crate::client::LinkEnds {
        link: craked_end.into(),
        said: docker_said.into(),
    };
    (ends, tokio::net::UnixStream::from_std(helper_end).unwrap())
}

/// Globex, once it's past `what`.
async fn settled(app: &mut App, what: &str) -> crate::client::Tunnel {
    app.within(Duration::from_secs(8), what, |m| {
        globex(&m.tunnels).is_some_and(|t| matches!(t.state.as_str(), "trouble" | "connected"))
    })
    .await;
    globex(&app.model.tunnels).unwrap().clone()
}

/// A tunnel through another machine: the app hands craked its ends of the
/// helper's stream and of docker's stderr as descriptors (`OpenLink`).
/// Docker that couldn't start the helper: its words are the tunnel's why.
/// A helper that did (crake-link's own serve, in this process): craked
/// hears its Hello, then makes its device, which a test without root
/// can't, so it's in trouble saying so; never that the other machine said
/// nothing, which is what a descriptor lost on the way gives.
/// Docker said a link's container stopped (the app hears it, craked
/// can't): a tunnel already in trouble stopped before, so nothing more is
/// said (link_netns.rs proves the line for one that's up).
/// Its own trouble may still be logged meanwhile (run 47569568504: two
/// lines), so only the stop's line is looked for; a refused call fails
/// `settle`.
async fn stopped_in_trouble(app: &mut App) {
    app.send(Command::MachineStopped(GLOBEX.into()));
    app.settle(Duration::from_millis(300)).await;
    let said = app.model.log.iter().map(|e| e.message.as_str());
    let stop = said.filter(|m| m.ends_with("globex-vpn stopped.")).count();
    assert_eq!(stop, 0, "a tunnel in trouble: its stop isn't said");
}

async fn linked(app: &mut App) {
    use crake_proto::link::{Device, Hello, Helper, Inside, VERSION, Via, Vpn};
    // practices-allow types: New tunnel's fields as craked's API carries them
    let mut added = fields(&[("display_name", "Globex"), ("protocol", "link")]);
    added.insert("gateway".into(), "container:globex-vpn".into());
    app.send(Command::AddTunnel(added));
    app.until("Globex added", |m| globex(&m.tunnels).is_some())
        .await;

    let no_such = "docker: Error response from daemon: No such container: globex-vpn.";
    let (ends, helper_end) = link_ends(&format!("{no_such}\n"));
    drop(helper_end);
    app.send(Command::OpenLink(GLOBEX.into(), std::sync::Arc::new(ends)));
    let refused = settled(app, "Globex refused by docker").await;
    assert!(
        refused.why.contains(no_such),
        "docker's words aren't the why: {}",
        refused.why
    );

    let (ends, helper_end) = link_ends("");
    let hello = Hello {
        version: VERSION,
        helper: Helper("crake-link wire test".into()),
        via: Via::Device {
            name: Device("tun0".into()),
        },
    };
    let (_, vpn) = tokio::sync::watch::channel(Vpn::Up(Inside {
        addresses: vec![],
        dns: vec![],
        domains: vec![],
        gateways: vec![],
    }));
    let helper = tokio::spawn(crake_link::serve(
        helper_end,
        hello,
        vpn,
        Duration::from_secs(1),
    ));
    app.send(Command::OpenLink(GLOBEX.into(), std::sync::Arc::new(ends)));
    // Past the first attempt's trouble: switched on again, then settled.
    app.until("Globex switched on again", |m| {
        globex(&m.tunnels).is_some_and(|t| !t.why.contains(no_such))
    })
    .await;
    let past = settled(app, "Globex past its Hello").await;
    assert!(
        !past.why.contains("say what it is"),
        "the Hello never reached craked ({}): {}",
        past.state,
        past.why
    );
    stopped_in_trouble(app).await;
    app.send(Command::Disconnect(GLOBEX.into()));
    app.send(Command::RemoveTunnel(GLOBEX.into()));
    app.until("Globex gone", |m| globex(&m.tunnels).is_none())
        .await;
    helper.abort();
}
