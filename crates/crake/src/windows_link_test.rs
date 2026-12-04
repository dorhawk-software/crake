//! Windows: a tunnel through another machine against the installed craked
//! service (CI's windows-gateways job, after Crake's installer). The test
//! plays the app with pipes of its own instead of docker's: it hands
//! craked their handles' values (`OpenLink`), which craked takes over from
//! this process, and serves the helper in-process on the other ends, as
//! `docker run -i` would run it in Docker's Linux machine. craked makes its
//! tap-windows6 adapter, crake-globex, in TUN mode; hosts added to the
//! tunnel are routed there and a connection to each is answered by the
//! engine through the adapter: the helper here can't keep to a device
//! (that's Linux's), so each is refused at once, where without the link it
//! would wait. Docker itself isn't on GitHub's Windows runners for Linux;
//! the app's docker side is `scripts/link-e2e-test.sh`'s (Linux).
//!
//! Skipped unless CRAKE_E2E=1.

use std::collections::HashMap;
use std::net::{SocketAddr, TcpStream};
use std::os::windows::io::OwnedHandle;
use std::sync::Arc;
use std::time::Duration;

use crake_proto::link::{Device, Hello, Helper, Inside, VERSION, Via, Vpn};

use crate::client::{self, Command, LinkEnds};
use crate::test_app::{App, enabled};

const GLOBEX: &str = "globex";
const ADAPTER: &str = "crake-globex";
/// The company's hosts, as added to the tunnel.
const HOST4: &str = "203.0.113.14";
const HOST6: &str = "2001:db8::14";
/// How long the app waits for the engine's answer: it comes at once.
const ANSWER_WITHIN: Duration = Duration::from_secs(5);

/// PowerShell's answer to `cmd`.
fn ps(cmd: &str) -> String {
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", cmd])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

/// The adapter Windows sends `host` out of.
fn way(host: &str) -> String {
    ps(&format!(
        "(Find-NetRoute -RemoteIPAddress {host} | Select-Object -First 1).InterfaceAlias"
    ))
    .trim()
    .to_owned()
}

/// What the helper says it is: a Linux helper's Hello.
fn hello() -> Hello {
    Hello {
        version: VERSION,
        helper: Helper("crake-link in windows_link_test.rs".into()),
        via: Via::Device {
            name: Device("tun0".into()),
        },
    }
}

/// What the app hears when it connects to `host`'s port 443.
fn connect(host: &str) -> std::io::Result<TcpStream> {
    let at = SocketAddr::new(host.parse().unwrap(), 443);
    TcpStream::connect_timeout(&at, ANSWER_WITHIN)
}

/// A pipe's end as tokio reads or writes it.
fn tokio_end(end: impl Into<OwnedHandle>) -> tokio::fs::File {
    tokio::fs::File::from_std(std::fs::File::from(end.into()))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tunnel_through_another_machine_on_windows() {
    if !enabled() {
        return;
    }
    let mut app = added().await;
    let helper = switched_on(&mut app).await;
    answered(&mut app).await;
    switched_off(&mut app).await;
    drop(helper);
}

/// The installed service, with Globex added afresh.
async fn added() -> App {
    let (tx, updates) = async_channel::unbounded();
    let mut app = App::new(client::start(tx), updates);
    app.within(Duration::from_secs(30), "the craked service", |m| {
        m.reachable == Some(true) && !m.settings.is_empty()
    })
    .await;
    if app.state(GLOBEX).is_some() {
        app.send(Command::RemoveTunnel(GLOBEX.into()));
        app.until("an old Globex gone", |m| {
            !m.tunnels.iter().any(|t| t.name == GLOBEX)
        })
        .await;
    }
    // practices-allow types: New tunnel's fields as craked's API carries them
    let fields: HashMap<String, String> = [
        ("display_name", "Globex"),
        ("protocol", "link"),
        ("gateway", "container:globex-vpn"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect();
    app.send(Command::AddTunnel(fields));
    app.until("Globex added", |m| {
        m.tunnels.iter().any(|t| t.name == GLOBEX)
    })
    .await;
    app
}

/// The helper in-process and what it says on, ended when dropped.
struct Running {
    serving: tokio::task::JoinHandle<Result<(), crake_link::Error>>,
    _said: std::io::PipeWriter,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.serving.abort();
    }
}

/// docker's three pipes as the app would have them, their app ends handed
/// to craked, the helper served on the others; Globex on, on its adapter.
async fn switched_on(app: &mut App) -> Running {
    let (helper_reads, app_writes) = std::io::pipe().unwrap();
    let (app_reads, helper_writes) = std::io::pipe().unwrap();
    let (said_read, said_write) = std::io::pipe().unwrap();
    let serving = tokio::spawn(crake_link::serve(
        tokio::io::join(tokio_end(helper_reads), tokio_end(helper_writes)),
        hello(),
        up(),
        Duration::from_secs(1),
    ));
    let ends = LinkEnds {
        stdin: app_writes.into(),
        stdout: app_reads.into(),
        stderr: said_read.into(),
    };
    app.send(Command::OpenLink(GLOBEX.into(), Arc::new(ends)));
    app.within(
        Duration::from_secs(60),
        "Globex on through its helper",
        |m| {
            m.tunnels
                .iter()
                .any(|t| t.name == GLOBEX && t.state == "connected")
        },
    )
    .await;
    let shown = ps(&format!(
        "Get-NetIPAddress -InterfaceAlias {ADAPTER} | Format-List IPAddress"
    ));
    assert!(shown.contains("198.18."), "its address: {shown}");
    Running {
        serving,
        _said: said_write,
    }
}

/// Hosts added to Globex go out of its adapter, and the engine answers a
/// connection to each at once.
async fn answered(app: &mut App) {
    app.send(Command::AddHosts(
        GLOBEX.into(),
        vec![HOST4.into(), HOST6.into()],
    ));
    app.settle(Duration::from_secs(2)).await;
    assert_eq!(way(HOST4), ADAPTER);
    assert_eq!(way(HOST6), ADAPTER);
    let (v4, v6) = tokio::task::spawn_blocking(|| (connect(HOST4), connect(HOST6)))
        .await
        .unwrap();
    for (host, said) in [(HOST4, v4), (HOST6, v6)] {
        assert_eq!(
            said.as_ref().map_err(std::io::Error::kind).err(),
            Some(std::io::ErrorKind::ConnectionRefused),
            "{host}: {said:?}"
        );
    }
}

/// Switched off: its adapter goes; then Globex goes.
async fn switched_off(app: &mut App) {
    app.send(Command::Disconnect(GLOBEX.into()));
    app.within(Duration::from_secs(30), "Globex off", |m| {
        m.tunnels
            .iter()
            .any(|t| t.name == GLOBEX && t.state == "off")
    })
    .await;
    let gone = ps(&format!(
        "Get-NetAdapter -Name {ADAPTER} -ErrorAction SilentlyContinue"
    ));
    assert!(!gone.contains(ADAPTER), "its adapter went: {gone}");
    app.send(Command::RemoveTunnel(GLOBEX.into()));
    app.settle(Duration::from_secs(1)).await;
}

/// The VPN inside, up from the start (nothing to tell about it).
fn up() -> tokio::sync::watch::Receiver<Vpn> {
    tokio::sync::watch::channel(Vpn::Up(Inside {
        addresses: vec![],
        dns: vec![],
        domains: vec![],
        gateways: vec![],
    }))
    .1
}
