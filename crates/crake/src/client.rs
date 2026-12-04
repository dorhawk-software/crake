//! The connection to craked, on its own thread with its own runtime: the
//! system bus normally, or the private socket a development run of craked
//! opens in the user's runtime directory. Keeps trying while craked is away.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Traffic is fetched this often; the log's last LOG_ENTRIES entries are
/// enough for the log window's days (kept 30 days).
const TRAFFIC_EVERY: Duration = Duration::from_secs(20);
const LOG_ENTRIES: u32 = 5000;

use crake_proto::{BUS_NAME, BUS_PATH, LogEntry, TunnelState};
use futures_util::StreamExt;
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error;
use zbus::Connection;
use zbus::OwnedVariant;

pub use crate::link::LinkEnds;

/// craked's live view, read: another version's that doesn't read is
/// nothing live.
// practices-allow contracts: craked may be another version than the app
fn live(json: &str) -> crake_proto::live::Live {
    serde_json::from_str(json).unwrap_or_default()
}

/// What the UI asks of craked.
#[derive(Clone, Debug)]
pub enum Command {
    Connect(String),
    /// Connect with a sign-in done here (keys as `Session::to_map`).
    ConnectWithSession(String, crake_proto::Session),
    Disconnect(String),
    Undo(String, Vec<String>),
    Redo(String, Vec<String>),
    /// Send hosts through another tunnel that answered too (from, to, hosts).
    Move(String, String, Vec<String>),
    /// Tunnel detail's "Add" (the tunnel, and what was typed): a name,
    /// a pattern, an address or a network.
    Add(String, String),
    /// Send hosts through a tunnel (an "Ask me first" answer).
    AddHosts(String, Vec<String>),
    /// A short name is a tunnel's full name from now on (tunnel, short, full).
    UseShortName(String, String, String),
    /// Keep hosts or networks on a tunnel.
    Pin(String, Vec<String>),
    Unpin(String, String),
    Forget(String, String),
    ForgetLearned(String),
    DismissTrouble(String),
    /// OpenVPN: the user's answer to question `id` of a tunnel's sign-in.
    Answer(String, u32, String),
    /// An OpenVPN 3 session's process outlived its session (tunnel or "",
    /// profile, process).
    LeftRunning(String, String, u32),
    /// Tunnel detail: its hosts and its traffic today.
    Hosts(String),
    TunnelTraffic(String),
    /// The Traffic window: the counters right now.
    Live,
    /// OpenVPN 3: route through a session's device (its fields) / it ended.
    Attach(String, HashMap<String, String>),
    Detach(String, String),
    /// A tunnel through another machine: craked takes its ends of the
    /// helper's stream and of docker's stderr (`OpenLink`).
    OpenLink(String, std::sync::Arc<LinkEnds>),
    /// New tunnel: its fields; Settings → Tunnels: change or remove one.
    AddTunnel(HashMap<String, String>),
    UpdateTunnel(String, HashMap<String, String>),
    RemoveTunnel(String),
    /// A Settings window value, in its text form.
    SetSetting(String, String),
    ClearLog,
}

/// What craked tells the UI.
#[derive(Clone, Debug)]
pub enum Update {
    /// craked can be reached (or not).
    Reachable(bool),
    /// craked's version, as it starts serving ("" when it doesn't say).
    ServiceVersion(String),
    Tunnels(Vec<Tunnel>),
    /// The recent log, oldest first (on every new connection).
    Log(Vec<LogEntry>),
    /// One new entry, as it's written.
    Appended(LogEntry),
    /// A command failed; the message is craked's sentence.
    Failed(String),
    /// Direct traffic per minute, last hour.
    Traffic(Vec<(u64, u64)>),
    /// All traffic per minute, two days (the log's day chart).
    Days(Vec<(u64, u64)>),
    /// craked's settings, each in its text form.
    Settings(HashMap<String, String>),
    /// What came of tunnel detail's "Add".
    AddAnswered(Adding),
    /// A tunnel was added (its name), from New tunnel.
    Added(String),
    /// A tunnel's hosts (craked's HostDetails rows).
    Hosts(String, Vec<HashMap<String, String>>),
    /// Bytes through a tunnel per minute, two days.
    TunnelTraffic(String, Vec<(u64, u64)>),
    /// The counters right now (the Traffic window).
    Live(crake_proto::live::Live),
    /// craked wouldn't route through an OpenVPN 3 session (it clashes with
    /// a tunnel that's up): the app ends it.
    AttachRefused(String),
    /// craked's view of the computer, line by line, for helpdesk copies.
    Diagnostics(Vec<String>),
    /// OpenVPN: what a tunnel's sign-in asks the user (craked's `Asking`:
    /// id, kind, label, url, retry).
    Asking(String, HashMap<String, String>),
}

/// Tunnel detail's "Add" and its answer: the row it's in, or craked's
/// sentence for why not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adding {
    // practices-allow types: the tunnel's name, as everywhere in the app
    pub tunnel: String,
    pub text: String,
    pub answer: Result<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tunnel {
    pub name: String,
    pub display: String,
    /// off | connecting | connected | trouble
    pub state: String,
    pub hosts: u32,
    pub address: String,
    pub gateway: String,
    pub protocol: String,
    pub user: String,
    pub auth_args: Vec<String>,
    pub extra_args: Vec<String>,
    /// craked keeps a sign-in: switching on needs no new one.
    pub signed_in: bool,
    /// From IT (managed.d): read-only, with its policy in plain words.
    pub managed: bool,
    /// "ACME IT allows learning for **.acme.internal" (empty for your own).
    pub policy: String,
    pub full_tunnel: bool,
    pub managed_file: String,
    /// A managed tunnel's scope: names and networks it may learn.
    pub learn: Vec<String>,
    /// Domains whose names go to its DNS (pushed, plus configured).
    pub dns_domains: Vec<String>,
    /// "app" (added in Crake: may be changed), "config" or "managed".
    pub source: String,
    /// Networks the gateway pushed when it last connected (hints).
    pub split_include: Vec<String>,
    /// Who set a managed tunnel up ("ACME IT").
    pub organisation: String,
    /// An app tunnel's fields in text form (AddTunnel's keys), for editing.
    pub own: HashMap<String, String>,
    /// When it came up (seconds since the epoch; 0 when off).
    pub since: u64,
    /// How its packets travel now: DTLS, ESP, TLS, UDP, TCP (or unknown).
    pub transport: String,
    /// Its DNS servers, while up.
    pub dns: Vec<String>,
    /// Why it can't be switched on now: "Turn ACME off to use Nordbank.
    /// Both use 10.0.0.2 for DNS." (empty when it can).
    pub clash: String,
    /// Its DNS doesn't answer (craked answers known names from memory).
    pub dns_down: bool,
    /// In trouble: why, as the log says it (crake_proto::trouble).
    pub why: String,
    /// OpenVPN: the id of what its sign-in asks the user now (0: nothing);
    /// `Update::Asking` says what.
    pub asking: u32,
}

/// The certificate a tunnel signs in with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Certificate {
    /// Crake's copy, in the keyring.
    Kept,
    SmartCard,
    /// A file the configuration names.
    File,
}

impl Tunnel {
    /// What the service says of it; a word this Crake doesn't know is off.
    pub fn is(&self) -> TunnelState {
        let word = self.state.as_str();
        TunnelState::deserialize(IntoDeserializer::<Error>::into_deserializer(word))
            .unwrap_or(TunnelState::Off)
    }

    /// Its certificate, when it signs in with one.
    pub fn certificate(&self) -> Option<Certificate> {
        // practices-allow types: the fields arrive as text over D-Bus, and are read into a type here
        if self.own.get("sign_in")? != "certificate" {
            return None;
        }
        // practices-allow types: the fields arrive as text over D-Bus, and are read into a type here
        let certificate = &self.own["certificate"];
        Some(match certificate.split_once(':') {
            Some(("pkcs11", _)) => Certificate::SmartCard,
            // practices-allow types: craked's word for its own kept copy
            None if certificate == "keyring" => Certificate::Kept,
            Some(_) | None => Certificate::File,
        })
    }
}

pub fn start(updates: async_channel::Sender<Update>) -> async_channel::Sender<Command> {
    spawn(None, updates)
}

/// The same, always on this socket (tests: a craked of their own).
#[cfg(all(test, unix))]
pub fn start_on(
    socket: PathBuf,
    updates: async_channel::Sender<Update>,
) -> async_channel::Sender<Command> {
    spawn(Some(socket), updates)
}

/// The socket the app's client was given (tests: their own craked's), so
/// a report asks the same craked (`report::gather`).
static SOCKET: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

/// The craked the app talks to: its socket, when it was given one.
pub(crate) fn socket() -> Option<PathBuf> {
    SOCKET.lock().ok().and_then(|s| s.clone())
}

fn spawn(
    socket: Option<PathBuf>,
    updates: async_channel::Sender<Update>,
) -> async_channel::Sender<Command> {
    if let Ok(mut s) = SOCKET.lock() {
        s.clone_from(&socket);
    }
    let (commands, incoming) = async_channel::unbounded();
    std::thread::Builder::new()
        .name("craked-client".into())
        .spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("a runtime for the D-Bus client");
            rt.block_on(run(socket, updates, incoming));
        })
        .expect("a thread for the D-Bus client");
    commands
}

/// The development socket, if a development craked is running.
fn dev_socket() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("CRAKE_SOCKET") {
        return Some(p.into());
    }
    let dir = std::env::var_os("XDG_RUNTIME_DIR")?;
    let p = PathBuf::from(dir).join("crake-dev.sock");
    p.exists().then_some(p)
}

pub(crate) async fn connect(socket: Option<&Path>) -> zbus::Result<(Connection, bool)> {
    match socket.map(Path::to_path_buf).or_else(dev_socket) {
        Some(path) => Ok((crate::sys::connect_dev(&path).await?, true)),
        None => crate::sys::connect_craked().await,
    }
}

async fn run(
    socket: Option<PathBuf>,
    updates: async_channel::Sender<Update>,
    commands: async_channel::Receiver<Command>,
) {
    let mut reachable = None;
    loop {
        let result = session(socket.as_deref(), &updates, &commands, &mut reachable).await;
        if let Err(e) = result {
            tracing_like(&format!("craked: {e}"));
        }
        if reachable != Some(false) {
            reachable = Some(false);
            if updates.send(Update::Reachable(false)).await.is_err() {
                return;
            }
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

fn tracing_like(msg: &str) {
    if std::env::var_os("CRAKE_DEBUG").is_some() {
        eprintln!("{msg}");
    }
}

pub(crate) struct Api {
    pub(crate) conn: Connection,
    pub(crate) p2p: bool,
}

impl Api {
    pub(crate) async fn call<B, R>(&self, method: &str, body: &B) -> zbus::Result<R>
    where
        B: serde::Serialize + zbus::DynamicType,
        R: for<'d> zbus::wire::DynamicDeserialize<'d>,
    {
        let dest = (!self.p2p).then_some(BUS_NAME);
        let reply = self
            .conn
            .call_method(dest, BUS_PATH, Some(BUS_NAME), method, body)
            .await?;
        reply.body().deserialize()
    }

    async fn tunnels(&self) -> zbus::Result<Vec<Tunnel>> {
        let raw: Vec<HashMap<String, OwnedVariant>> = self.call("ListTunnels", &()).await?;
        Ok(raw.iter().map(tunnel).collect())
    }

    /// craked's version (its `Version` property).
    pub(crate) async fn version(&self) -> zbus::Result<String> {
        let dest = (!self.p2p).then_some(BUS_NAME);
        let reply = self
            .conn
            .call_method(
                dest,
                BUS_PATH,
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &(BUS_NAME, "Version"),
            )
            .await?;
        let value: OwnedVariant = reply.body().deserialize()?;
        String::try_from(value)
    }

    pub(crate) async fn log(&self, count: u32) -> zbus::Result<Vec<LogEntry>> {
        let raw: Vec<String> = self.call("RecentLog", &(count,)).await?;
        Ok(raw
            .iter()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect())
    }
}

fn tunnel(d: &HashMap<String, OwnedVariant>) -> Tunnel {
    let text = |k: &str| {
        d.get(k)
            .and_then(|v| String::try_from(v.clone()).ok())
            .unwrap_or_default()
    };
    let strings = |k: &str| {
        d.get(k)
            .and_then(|v| Vec::<String>::try_from(v.clone()).ok())
            .unwrap_or_default()
    };
    let flag = |k: &str| {
        d.get(k)
            .and_then(|v| bool::try_from(v.clone()).ok())
            .unwrap_or(false)
    };
    Tunnel {
        name: text("name"),
        display: text("display_name"),
        state: text("state"),
        hosts: d
            .get("hosts")
            .and_then(|v| u32::try_from(v.clone()).ok())
            .unwrap_or(0),
        address: text("address"),
        gateway: text("gateway"),
        protocol: text("protocol"),
        user: text("user"),
        auth_args: strings("auth_args"),
        extra_args: strings("extra_args"),
        signed_in: flag("signed_in"),
        managed: flag("managed"),
        policy: text("policy"),
        full_tunnel: flag("full_tunnel"),
        managed_file: text("managed_file"),
        learn: strings("learn"),
        dns_domains: strings("dns_domains"),
        source: text("source"),
        split_include: strings("split_include"),
        organisation: text("organisation"),
        own: d
            .get("own")
            .and_then(|v| HashMap::<String, String>::try_from(v.clone()).ok())
            .unwrap_or_default(),
        since: d
            .get("since")
            .and_then(|v| u64::try_from(v.clone()).ok())
            .unwrap_or(0),
        transport: text("transport"),
        dns: strings("dns"),
        clash: text("clash"),
        dns_down: flag("dns_down"),
        why: text("why"),
        asking: d
            .get("asking")
            .and_then(|v| u32::try_from(v.clone()).ok())
            .unwrap_or(0),
    }
}

/// The tunnels, then what any of them newly asks (each question once).
async fn send_tunnels(
    api: &Api,
    tunnels: Vec<Tunnel>,
    asked: &mut HashMap<String, u32>,
    updates: &async_channel::Sender<Update>,
) -> bool {
    let new: Vec<String> = tunnels
        .iter()
        .filter(|t| t.asking != 0 && asked.get(&t.name) != Some(&t.asking))
        .map(|t| t.name.clone())
        .collect();
    for t in &tunnels {
        asked.insert(t.name.clone(), t.asking);
    }
    if updates.send(Update::Tunnels(tunnels)).await.is_err() {
        return false;
    }
    for t in new {
        if let Ok(ask) = api
            .call::<_, HashMap<String, String>>("Asking", &(t.clone(),))
            .await
            && !ask.is_empty()
            && updates.send(Update::Asking(t, ask)).await.is_err()
        {
            return false;
        }
    }
    true
}

/// craked's name changing owner on the bus: it stopped, or a new one
/// (perhaps a newer version) took over.
async fn owner_changes(conn: &Connection) -> zbus::Result<zbus::MessageStream> {
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("org.freedesktop.DBus")
        .interface("org.freedesktop.DBus")
        .member("NameOwnerChanged")
        .add_arg(BUS_NAME)
        .build()?;
    zbus::MessageStream::for_match_rule(rule, conn, None).await
}

async fn session(
    socket: Option<&Path>,
    updates: &async_channel::Sender<Update>,
    commands: &async_channel::Receiver<Command>,
    reachable: &mut Option<bool>,
) -> zbus::Result<()> {
    let (conn, p2p) = connect(socket).await?;
    let api = Api {
        conn: conn.clone(),
        p2p,
    };
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface(BUS_NAME)
        .build()?;
    let mut signals = zbus::MessageStream::for_match_rule(rule, &conn, None).await?;
    // On the system bus a craked that restarts (a package update) doesn't
    // end this connection: the session ends instead, so everything is read
    // again from the new craked, its version included ("Crake was updated
    // to X. Restart it to finish." never came before).
    let mut owners = match p2p {
        true => None,
        false => Some(owner_changes(&conn).await?),
    };

    let send = |u: Update| async { updates.send(u).await.is_ok() };
    // What each tunnel's sign-in last asked (OpenVPN), said once each.
    let mut asked: HashMap<String, u32> = HashMap::new();
    let mut traffic_tick = tokio::time::interval(TRAFFIC_EVERY);
    let tunnels = api.tunnels().await?;
    // Enough for the log window's days (kept for 30 days).
    let log = api.log(LOG_ENTRIES).await?;
    // Older craked without settings: the window shows the defaults.
    let settings = api
        .call::<_, HashMap<String, String>>("Settings", &())
        .await
        .unwrap_or_default();
    let version = api.version().await.unwrap_or_default();
    *reachable = Some(true);
    if !(send(Update::Reachable(true)).await
        && send(Update::ServiceVersion(version)).await
        && send_tunnels(&api, tunnels, &mut asked, updates).await
        && send(Update::Log(log)).await
        && send(Update::Settings(settings)).await)
    {
        return Ok(());
    }

    loop {
        tokio::select! {
            _ = traffic_tick.tick() => {
                // Older craked without the counters: no bars, nothing else breaks.
                if let Ok(d) = api.call::<_, Vec<(u64, u64)>>("TrafficDays", &()).await
                    && !send(Update::Days(d)).await
                {
                    return Ok(());
                }
                if let Ok(t) = api.call::<_, Vec<(u64, u64)>>("TrafficLastHour", &()).await
                    && !send(Update::Traffic(t)).await
                {
                    return Ok(());
                }
                // craked's view of the computer, for helpdesk copies (an
                // older craked has none: nothing is sent).
                if let Ok(d) = api.call::<_, Vec<String>>("Diagnostics", &()).await
                    && !send(Update::Diagnostics(d)).await
                {
                    return Ok(());
                }
            }
            Some(_) = async {
                match owners.as_mut() {
                    Some(o) => o.next().await,
                    None => std::future::pending().await,
                }
            } => {
                return Err(zbus::Error::Failure("craked was restarted".into()));
            }
            msg = signals.next() => {
                let Some(Ok(msg)) = msg else {
                    return Err(zbus::Error::Failure("the connection to craked ended".into()));
                };
                let header = msg.header();
                match header.member().map(|m| m.as_str()) {
                    Some("SettingsChanged") => {
                        let settings = api.call::<_, HashMap<String, String>>("Settings", &()).await?;
                        if !send(Update::Settings(settings)).await { return Ok(()); }
                    }
                    Some("TunnelChanged") => {
                        let tunnels = api.tunnels().await?;
                        if !send_tunnels(&api, tunnels, &mut asked, updates).await { return Ok(()); }
                        // What changed with it: devices, DNS.
                        if let Ok(d) = api.call::<_, Vec<String>>("Diagnostics", &()).await
                            && !send(Update::Diagnostics(d)).await { return Ok(()); }
                    }
                    Some("LogAppended") => {
                        let json: String = msg.body().deserialize()?;
                        if let Ok(entry) = serde_json::from_str::<LogEntry>(&json)
                            && !send(Update::Appended(entry)).await { return Ok(()); }
                        // Host counts change with decisions.
                        let tunnels = api.tunnels().await?;
                        if !send_tunnels(&api, tunnels, &mut asked, updates).await { return Ok(()); }
                    }
                    _ => {}
                }
            }
            cmd = commands.recv() => {
                let Ok(cmd) = cmd else { return Ok(()) };
                let result: zbus::Result<()> = match cmd {
                                        Command::Connect(t) => api.call::<_, ()>("Connect", &(t,)).await,
                    Command::ConnectWithSession(t, session) => {
                        let map: HashMap<String, String> = session.to_map().into_iter().collect();
                        api.call::<_, ()>("ConnectWithSession", &(t, map)).await
                    }
                    Command::Disconnect(t) => api.call::<_, ()>("Disconnect", &(t,)).await,
                    Command::Undo(t, hosts) => api.call::<_, String>("Undo", &(t, hosts)).await.map(drop),
                    Command::Redo(t, hosts) => api.call::<_, String>("Redo", &(t, hosts)).await.map(drop),
                    Command::Move(from, to, hosts) => {
                        api.call::<_, String>("MoveHosts", &(from, to, hosts)).await.map(drop)
                    }
                    Command::Add(tunnel, text) => {
                        let answer = api.call::<_, String>("Add", &(tunnel.clone(), text.clone())).await;
                        let answer = match answer {
                            Ok(target) => Ok(target),
                            Err(e) => Err(error_text(&e).unwrap_or_else(|| e.to_string())),
                        };
                        if !send(Update::AddAnswered(Adding { tunnel, text, answer })).await { return Ok(()); }
                        Ok(())
                    }
                    Command::AddHosts(t, hosts) => {
                        let mut done = Ok(());
                        for h in hosts {
                            done = done.and(api.call::<_, String>("AddHost", &(t.clone(), h)).await.map(drop));
                        }
                        done
                    }
                    Command::UseShortName(t, short, full) => {
                        api.call::<_, String>("UseShortName", &(t, short, full)).await.map(drop)
                    }
                    Command::Attach(t, fields) => match api.call::<_, ()>("Attach", &(t.clone(), fields)).await {
                        Err(e) => {
                            if !send(Update::AttachRefused(t)).await { return Ok(()); }
                            Err(e)
                        }
                        ok => ok,
                    },
                    Command::Detach(t, why) => api.call::<_, ()>("Detach", &(t, why)).await,
                    #[cfg(unix)]
                    Command::OpenLink(t, ends) => {
                        let (link, said) = (zbus::Fd::from(&ends.link), zbus::Fd::from(&ends.said));
                        api.call::<_, ()>("OpenLink", &(t, link, said)).await
                    }
                    #[cfg(windows)]
                    Command::OpenLink(t, ends) => api.call::<_, ()>("OpenLink", &(t, ends.values())).await,
                    Command::Pin(t, targets) => {
                        let mut done = Ok(());
                        for x in targets {
                            done = done.and(api.call::<_, String>("Pin", &(t.clone(), x)).await.map(drop));
                        }
                        done
                    }
                    Command::Unpin(t, x) => api.call::<_, String>("Unpin", &(t, x)).await.map(drop),
                    Command::Forget(t, x) => api.call::<_, String>("Forget", &(t, x)).await.map(drop),
                    Command::ForgetLearned(t) => api.call::<_, String>("ForgetLearned", &(t,)).await.map(drop),
                    Command::DismissTrouble(t) => api.call::<_, ()>("DismissTrouble", &(t,)).await,
                    Command::Answer(t, id, text) => api.call::<_, ()>("Answer", &(t, id, text)).await,
                    Command::LeftRunning(t, profile, pid) => api.call::<_, ()>("LeftRunning", &(t, profile, pid)).await,
                    Command::Hosts(t) => match api.call::<_, Vec<HashMap<String, String>>>("HostDetails", &(t.clone(),)).await {
                        Ok(rows) => {
                            if !send(Update::Hosts(t, rows)).await { return Ok(()); }
                            Ok(())
                        }
                        Err(e) => Err(e),
                    },
                    Command::Live => match api.call::<_, String>("Live", &()).await {
                        Ok(json) => {
                            let live = live(&json);
                            if !send(Update::Live(live)).await { return Ok(()); }
                            Ok(())
                        }
                        Err(e) => Err(e),
                    },
                    Command::TunnelTraffic(t) => match api.call::<_, Vec<(u64, u64)>>("TunnelTraffic", &(t.clone(),)).await {
                        Ok(minutes) => {
                            if !send(Update::TunnelTraffic(t, minutes)).await { return Ok(()); }
                            Ok(())
                        }
                        Err(e) => Err(e),
                    },
                    Command::AddTunnel(fields) => match api.call::<_, String>("AddTunnel", &(fields,)).await {
                        Ok(name) => {
                            if !send(Update::Added(name)).await { return Ok(()); }
                            Ok(())
                        }
                        Err(e) => Err(e),
                    },
                    Command::UpdateTunnel(t, fields) => api.call::<_, ()>("UpdateTunnel", &(t, fields)).await,
                    Command::RemoveTunnel(t) => api.call::<_, ()>("RemoveTunnel", &(t,)).await,
                    Command::SetSetting(key, value) => {
                        api.call::<_, ()>("SetSetting", &(key, value)).await
                    }
                    Command::ClearLog => {
                        let done = api.call::<_, ()>("ClearLog", &()).await;
                        if done.is_ok() {
                            let log = api.log(LOG_ENTRIES).await?;
                            if !send(Update::Log(log)).await { return Ok(()); }
                        }
                        done
                    }
                };
                if let Err(e) = result {
                    let text = error_text(&e).unwrap_or_else(|| e.to_string());
                    if !send(Update::Failed(text)).await { return Ok(()); }
                }
            }
        }
    }
}

/// A D-Bus error reply's name ("org.freedesktop.DBus.Error.AccessDenied").
/// zbus 6 hands the standard ones over as `Error::FDO`, the rest (craked's
/// own words come as `Failed`, a standard one) as `MethodError`.
pub(crate) fn error_name(e: &zbus::Error) -> Option<String> {
    use zbus::DBusError;
    match e {
        zbus::Error::MethodError(name, ..) => Some(name.to_string()),
        zbus::Error::FDO(e) => Some(e.name().to_string()),
        _ => None,
    }
}

/// What a D-Bus error reply says, without its name: a refusal in the
/// service's own words, shown as it is (with zbus 6's `Display`, the
/// name came first: "org.freedesktop.DBus.Error.Failed: ACME isn't…").
pub(crate) fn error_text(e: &zbus::Error) -> Option<String> {
    use zbus::DBusError;
    match e {
        zbus::Error::MethodError(_, text, _) => text.clone(),
        zbus::Error::FDO(e) => e.description().map(str::to_owned),
        _ => None,
    }
}

#[cfg(test)]
mod error_tests {
    #[test]
    fn a_refusal_reads_in_the_services_words() {
        let refused = zbus::Error::from(zbus::fdo::Error::Failed(
            "ACME isn\u{2019}t one you added here.".into(),
        ));
        assert_eq!(
            super::error_text(&refused).as_deref(),
            Some("ACME isn\u{2019}t one you added here.")
        );
        assert_eq!(
            super::error_name(&refused).as_deref(),
            Some("org.freedesktop.DBus.Error.Failed")
        );
        assert_eq!(super::error_text(&zbus::Error::Unsupported), None);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    async fn wait(
        owners: &mut zbus::MessageStream,
        secs: u64,
    ) -> Result<Option<zbus::Result<zbus::Message>>, tokio::time::error::Elapsed> {
        tokio::time::timeout(Duration::from_secs(secs), owners.next()).await
    }

    /// A craked that restarts on the system bus (a package update) is
    /// noticed: its name changes owner. On a bus of the test's own, never
    /// this computer's.
    #[tokio::test]
    async fn a_restarted_craked_is_noticed() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("bus");
        let address = format!("unix:path={}", socket.display());
        let mut daemon = std::process::Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--address", &address])
            .spawn()
            .expect("dbus-daemon");
        for _ in 0..50 {
            if socket.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let on_bus = || async {
            zbus::connection::Builder::address(address.as_str())
                .build()
                .await
                .unwrap()
        };
        let app = on_bus().await;
        let mut owners = owner_changes(&app).await.unwrap();
        // Another program's name doesn't count.
        let other = on_bus().await;
        other.request_name("software.dorhawk.Other1").await.unwrap();
        assert!(wait(&mut owners, 1).await.is_err(), "not craked's name");
        // craked starts, stops, and a new one starts.
        let craked = on_bus().await;
        craked.request_name(BUS_NAME).await.unwrap();
        assert!(matches!(wait(&mut owners, 5).await, Ok(Some(Ok(_)))));
        drop(craked);
        assert!(matches!(wait(&mut owners, 5).await, Ok(Some(Ok(_)))));
        let again = on_bus().await;
        again.request_name(BUS_NAME).await.unwrap();
        assert!(matches!(wait(&mut owners, 5).await, Ok(Some(Ok(_)))));
        daemon.kill().ok();
        daemon.wait().ok();
    }
}
