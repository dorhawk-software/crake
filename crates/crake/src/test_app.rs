//! The app's side in tests against a real craked: its model, fed by the
//! app's own client, and the sign-in a person would do. Shared by the
//! Linux tests (wire, e2e, journey), Windows' (`windows_tests.rs`) and the
//! real gateways' on CI's Mac (`gateway_tests.rs`).

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use crate::client::{Command, Update};
use crate::model::Model;
use crate::signin::{self, Ask, Event, Reply, Spec};

/// The app's side: its model, fed by the client's updates.
pub(crate) struct App {
    pub model: Model,
    pub updates: async_channel::Receiver<Update>,
    commands: async_channel::Sender<Command>,
}

impl App {
    pub fn new(
        commands: async_channel::Sender<Command>,
        updates: async_channel::Receiver<Update>,
    ) -> Self {
        Self {
            model: Model::default(),
            updates,
            commands,
        }
    }

    pub fn send(&self, c: Command) {
        self.commands.send_blocking(c).unwrap();
    }

    /// Apply updates until `done` holds for the model (5 s at most).
    pub async fn until(&mut self, what: &str, done: impl Fn(&Model) -> bool) {
        self.within(Duration::from_secs(5), what, done).await;
    }

    pub async fn within(&mut self, wait: Duration, what: &str, done: impl Fn(&Model) -> bool) {
        let end = Instant::now() + wait;
        // How many updates came meanwhile: none says craked (or the way to
        // it) went quiet, rather than that it said something else.
        let mut heard = 0usize;
        while !done(&self.model) {
            let left = end.saturating_duration_since(Instant::now());
            match tokio::time::timeout(left, self.updates.recv()).await {
                Ok(Ok(Update::Failed(text))) => {
                    panic!("craked refused while waiting for {what}: {text}")
                }
                Ok(Ok(u)) => {
                    heard += 1;
                    self.model.apply(u);
                }
                _ => panic!(
                    "never saw {what} in {} s ({heard} updates from craked meanwhile); \
                     the tunnels then: {}",
                    wait.as_secs(),
                    self.tunnel_states()
                ),
            }
        }
    }

    /// The next question an OpenVPN tunnel's sign-in asks (30 s at most),
    /// applying what comes before it.
    pub async fn asked(&mut self, what: &str) -> std::collections::HashMap<String, String> {
        let end = Instant::now() + Duration::from_secs(30);
        loop {
            let left = end.saturating_duration_since(Instant::now());
            match tokio::time::timeout(left, self.updates.recv()).await {
                Ok(Ok(Update::Asking(_, ask))) => return ask,
                Ok(Ok(Update::Failed(text))) => {
                    panic!("craked refused while waiting for {what}: {text}")
                }
                Ok(Ok(u)) => {
                    self.model.apply(u);
                }
                _ => panic!(
                    "never asked {what} in 30 s; the tunnels then: {}",
                    self.tunnel_states()
                ),
            }
        }
    }

    /// "initech connecting (why), acme off": what a failure's message needs.
    fn tunnel_states(&self) -> String {
        self.model
            .tunnels
            .iter()
            .map(|t| format!("{} {} ({})", t.name, t.state, t.why))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Apply whatever arrives for `wait`.
    pub async fn settle(&mut self, wait: Duration) {
        let end = Instant::now() + wait;
        while let Ok(Ok(u)) = tokio::time::timeout(
            end.saturating_duration_since(Instant::now()),
            self.updates.recv(),
        )
        .await
        {
            self.model.apply(u);
        }
    }

    pub fn state(&self, tunnel: &str) -> Option<String> {
        self.model
            .tunnels
            .iter()
            .find(|t| t.name == tunnel)
            .map(|t| t.state.clone())
    }

    #[cfg(target_os = "linux")]
    pub fn logged(&self, message: &str) -> bool {
        self.model.log.iter().any(|e| e.message == message)
    }
}

/// craked's `mgr` serving on a private socket in `dir`, and the app's
/// client connected to it.
#[cfg(unix)]
pub(crate) fn serve(mgr: std::sync::Arc<craked::manager::Manager>, dir: &std::path::Path) -> App {
    use std::os::unix::fs::MetadataExt as _;
    let socket = dir.join("crake.sock");
    let owner = std::fs::metadata(dir).unwrap().uid();
    craked::dbus::serve_p2p(mgr, &socket, owner).unwrap();
    let (tx, updates) = async_channel::unbounded();
    App::new(crate::client::start_on(socket, tx), updates)
}

/// The test gateway: scripts/e2e's container, or wherever CRAKE_E2E_GATEWAY
/// says (the NixOS VM test's gateway VM).
pub(crate) fn gateway() -> String {
    std::env::var("CRAKE_E2E_GATEWAY").unwrap_or_else(|_| "https://198.51.100.10".into())
}

pub(crate) fn enabled() -> bool {
    if std::env::var("CRAKE_E2E").as_deref() == Ok("1") {
        return true;
    }
    eprintln!("skipped: run scripts/e2e-test.sh (needs Docker)");
    false
}

#[cfg(unix)]
fn route_fixture(dir: &tempfile::TempDir) -> std::sync::Arc<craked::manager::Manager> {
    use craked::config::{Config, Protocol, TunnelConfig};
    craked::manager::Manager::new(Config {
        log_path: dir.path().join("log"),
        state_path: dir.path().join("hosts.json"),
        managed_dir: dir.path().join("managed.d"),
        probing: false,
        use_resolved: false,
        apply_network: false,
        tunnels: ["nordbank", "initech"]
            .into_iter()
            .map(|name| TunnelConfig::new(name, "vpn.example", Protocol::Anyconnect))
            .collect(),
        ..Default::default()
    })
    .unwrap()
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failed_host_saves_reach_the_private_bus_without_success_events() {
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir().unwrap();
    let mgr = route_fixture(&dir);
    let socket = dir.path().join("crake.sock");
    craked::dbus::serve_p2p(mgr.clone(), &socket, dir.path().metadata().unwrap().uid()).unwrap();
    let (conn, p2p) = crate::client::connect(Some(&socket)).await.unwrap();
    let api = crate::client::Api { conn, p2p };
    let host = ("nordbank", "192.0.2.3");
    api.call::<_, String>("AddHost", &host).await.unwrap();
    let path = dir.path().join("hosts.json");
    let disk = std::fs::read(&path).unwrap();
    let count = mgr.log().recent(100).len();
    std::fs::create_dir(dir.path().join("hosts.tmp")).unwrap();
    for reply in [
        api.call::<_, String>("Pin", &host).await,
        api.call::<_, String>("Forget", &host).await,
        api.call::<_, String>("Add", &("nordbank", "wiki.acme.internal"))
            .await,
        api.call::<_, String>("AddHost", &("nordbank", "192.0.2.4"))
            .await,
    ] {
        let err = reply.unwrap_err();
        let text = crate::client::error_text(&err).unwrap();
        assert!(text.contains("save the host changes"), "{text}");
        let update = Update::Failed(text);
        assert!(crate::updates::host_save_notice(&update, true));
        assert!(!crate::updates::host_save_notice(&update, false));
        assert_eq!(mgr.log().recent(100).len(), count);
        assert_eq!(std::fs::read(&path).unwrap(), disk);
    }
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn legacy_route_actions_keep_the_released_wire_signatures() {
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir().unwrap();
    let mgr = route_fixture(&dir);
    let socket = dir.path().join("crake.sock");
    craked::dbus::serve_p2p(mgr.clone(), &socket, dir.path().metadata().unwrap().uid()).unwrap();
    let (conn, p2p) = crate::client::connect(Some(&socket)).await.unwrap();
    let api = crate::client::Api { conn, p2p };
    let hosts = vec!["192.0.2.3"];
    api.call::<_, String>("AddHost", &("nordbank", hosts[0]))
        .await
        .unwrap();
    let count = mgr.log().recent(100).len();
    for reply in [
        api.call::<_, String>("MoveHosts", &("nordbank", "initech", &hosts))
            .await,
        api.call::<_, String>("Undo", &("nordbank", &hosts)).await,
        api.call::<_, String>("Redo", &("nordbank", &hosts)).await,
    ] {
        let text = crate::client::error_text(&reply.unwrap_err()).unwrap();
        assert!(text.contains("temporarily unavailable"), "{text}");
    }
    // The tunnel is off, so its decision no longer holds.
    let made = mgr.log().recent(1).pop().unwrap().ts;
    for reply in [
        api.call::<_, String>("UndoAt", &(&made,)).await,
        api.call::<_, String>("MoveAt", &(&made, "initech")).await,
    ] {
        let text = crate::client::error_text(&reply.unwrap_err()).unwrap();
        assert!(text.contains("That route has changed"), "{text}");
    }
    assert_eq!(mgr.log().recent(100).len(), count);
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn legacy_route_actions_return_a_refusal_on_the_private_bus() {
    let dir = tempfile::tempdir().unwrap();
    let mgr = route_fixture(&dir);
    let mut app = serve(mgr.clone(), dir.path());
    app.until("ready", |m| m.reachable == Some(true)).await;
    let hosts = vec!["192.0.2.3".to_owned()];
    app.send(Command::AddHosts("nordbank".into(), hosts.clone()));
    app.until("ordinary add", |m| m.log.iter().any(|e| e.hosts == hosts))
        .await;
    let count = mgr.log().recent(100).len();
    for cmd in [
        Command::Move("nordbank".into(), "initech".into(), hosts.clone()),
        Command::Undo("nordbank".into(), hosts.clone()),
        Command::Redo("nordbank".into(), hosts),
    ] {
        app.model.failed = None;
        app.send(cmd);
        tokio::time::timeout(Duration::from_secs(5), async {
            while app.model.failed.is_none() && app.model.log.len() <= count {
                app.model.apply(app.updates.recv().await.unwrap());
            }
        })
        .await
        .expect("no reply to the route request");
        let (text, _) = app
            .model
            .failed
            .as_ref()
            .expect("legacy action reported success");
        assert!(text.contains("temporarily unavailable"), "{text}");
        assert_eq!(mgr.log().recent(100).len(), count);
    }
}

/// The sign-in window's part: trust the gateway's certificate, give the
/// password. Returns the session openconnect got.
pub(crate) async fn sign_in() -> crake_proto::Session {
    sign_in_to(&gateway()).await
}

/// The same at another gateway (the Windows test's second, on 8443).
pub(crate) async fn sign_in_to(gateway: &str) -> crake_proto::Session {
    let (session, asked) = sign_in_answering(gateway, &["hunter2"])
        .await
        .unwrap_or_else(|(asked, said)| panic!("refused after {asked:?}: {said:?}"));
    assert_eq!(asked, ["trust", "password"], "what the window asked");
    session
}

/// What the window asked ("trust", "user", "password"), in order.
pub(crate) type Asked = Vec<&'static str>;

/// The sign-in window's part at `gateway`, giving `passwords` in turn.
/// The session and what the window asked; or, asked for a password once
/// more than there are (refused), the sign-in cancelled, with what was
/// asked and the gateway's words with the last question.
pub(crate) async fn sign_in_answering(
    gateway: &str,
    passwords: &[&str],
) -> Result<(crake_proto::Session, Asked), (Asked, Option<String>)> {
    sign_in_as(gateway, "alice", passwords).await
}

/// `sign_in_answering` as another of the gateway's users (Globex's bob).
pub(crate) async fn sign_in_as(
    gateway: &str,
    user: &str,
    passwords: &[&str],
) -> Result<(crake_proto::Session, Asked), (Asked, Option<String>)> {
    let spec = Spec {
        tunnel: "acme".into(),
        display: "ACME".into(),
        gateway: gateway.to_owned(),
        protocol: "anyconnect".into(),
        user: user.into(),
        auth_args: vec![],
        extra_args: vec![],
        user_agent: None,
        keyring: false,
        certificate_kept: false,
        openconnect: None,
        trusted: None,
        command: None,
    };
    sign_in_with(spec, passwords).await
}

/// The sign-in window's part for `spec`, as the app opens it for a tunnel:
/// trust the gateway, then `passwords` in turn for whatever secret is
/// asked (the gateway's password, a certificate's).
pub(crate) async fn sign_in_with(
    spec: Spec,
    passwords: &[&str],
) -> Result<(crake_proto::Session, Asked), (Asked, Option<String>)> {
    sign_in_within(spec, Passwords(passwords), QUIET).await
}

/// How long a sign-in may say nothing before the gateway counts as quiet.
const QUIET: Duration = Duration::from_secs(20);

/// The passwords a sign-in answers with, in turn.
#[derive(Clone, Copy)]
struct Passwords<'a>(&'a [&'a str]);

/// What a sign-in came to: signed in, or turned away (what was asked, and
/// the last question's words).
type SignedIn = Result<(crake_proto::Session, Asked), (Asked, Option<String>)>;

/// A sign-in that said nothing for its quiet window. The test answers every
/// question at once, so openconnect was waiting on the gateway.
#[derive(Debug)]
struct Quiet;

/// The sign-in, asked once more if it went quiet: CI's way to the gateways
/// (Cloudflare) stalled one sign-in in 3 of 4 runs on 2026-12-02, at TLS
/// or at the HTTP answer after it, while the same gateways answered every
/// other. Decided with the user that day, as the practices' stuck renderer
/// is: once more, said in the log, and twice quiet fails (a gateway or a
/// question that stays silent would be silent again).
async fn sign_in_within(spec: Spec, passwords: Passwords<'_>, quiet: Duration) -> SignedIn {
    if let Ok(signed) = sign_in_once(spec.clone(), passwords, quiet).await {
        return signed;
    }
    eprintln!(
        "sign-in went quiet for {} s waiting on the gateway (CI's way to it stalls at times): asked once more",
        quiet.as_secs()
    );
    sign_in_once(spec, passwords, quiet).await.unwrap_or_else(|Quiet| {
        panic!(
            "sign-in went quiet twice, {} s each: the gateway, or a question the sign-in doesn't recognise (CRAKE_DEBUG shows openconnect's last line)",
            quiet.as_secs()
        )
    })
}

async fn sign_in_once(
    spec: Spec,
    passwords: Passwords<'_>,
    quiet: Duration,
) -> Result<SignedIn, Quiet> {
    let user = spec.user.clone();
    let (tx, events) = async_channel::unbounded();
    let replies = signin::start(spec, tx);
    let mut asked = Vec::new();
    let mut passwords = passwords.0.iter();
    loop {
        let event = tokio::time::timeout(quiet, events.recv())
            .await
            .map_err(|_| Quiet)?
            .expect("sign-in ended");
        let answer = match event {
            Event::Reached => continue,
            Event::Done(session) => return Ok(Ok((session, asked))),
            Event::Failed(why) => panic!("sign-in failed: {why} (asked {asked:?})"),
            Event::Prompt(p) => match p.ask {
                Ask::TrustServer { fingerprint, .. } => {
                    assert!(fingerprint.is_some(), "the window shows the fingerprint");
                    asked.push("trust");
                    "yes"
                }
                Ask::CertificatePassword { .. } => {
                    asked.push("certificate password");
                    let Some(password) = passwords.next() else {
                        replies.send(Reply::Cancel).await.unwrap();
                        return Ok(Err((asked, p.words)));
                    };
                    password
                }
                Ask::Secret => {
                    asked.push("password");
                    let Some(password) = passwords.next() else {
                        replies.send(Reply::Cancel).await.unwrap();
                        return Ok(Err((asked, p.words)));
                    };
                    password
                }
                // Asked again, openconnect may ask the username too.
                Ask::Text if p.label.to_lowercase().contains("user") => {
                    asked.push("user");
                    user.as_str()
                }
                // A gateway's groups (scripts/e2e/start.sh's on 8445).
                Ask::Choice(options) if options.iter().any(|o| o == "Engineering") => {
                    asked.push("group");
                    "Engineering"
                }
                other => panic!("unexpected question {other:?} ({})", p.label),
            },
            // openconnect's sign-in sends none of the others.
            other => unreachable!("not openconnect's: {other:?}"),
        };
        replies
            .send(Reply::Answer {
                text: answer.into(),
                remember: false,
                keep_certificate: false,
            })
            .await
            .unwrap();
    }
}

/// An HTTP GET on a fresh connection, as an app would.
pub(crate) fn get(ip: &str, within: Duration) -> std::io::Result<String> {
    let addr = SocketAddr::new(ip.parse().unwrap(), 80);
    let mut s = TcpStream::connect_timeout(&addr, within)?;
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    s.write_all(b"GET / HTTP/1.0\r\n\r\n")?;
    let mut body = String::new();
    s.read_to_string(&mut body)?;
    Ok(body)
}

pub(crate) fn connected(m: &Model) -> bool {
    m.tunnels
        .iter()
        .any(|t| t.name == "acme" && t.state == "connected")
}

/// ACME off (Linux's e2e test and Windows' VM test).
#[cfg(any(target_os = "linux", windows))]
pub(crate) fn off(m: &Model) -> bool {
    m.tunnels
        .iter()
        .any(|t| t.name == "acme" && t.state == "off")
}

// The fakes are shell scripts.
#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// A fake openconnect for `spec`: it says nothing for 5 s on its
    /// first `stalls` runs (a gateway's answer that doesn't come), then
    /// signs in at once.
    fn stalling(dir: &std::path::Path, stalls: u32) -> Spec {
        use std::os::unix::fs::PermissionsExt;
        let fake = dir.join("openconnect");
        let runs = dir.join("runs");
        std::fs::write(
            &fake,
            format!(
                "#!/bin/sh\n\
                 echo x >> '{runs}'\n\
                 [ \"$(wc -l < '{runs}')\" -le {stalls} ] && exec sleep 5\n\
                 echo \"COOKIE='c'\"; echo \"CONNECT_URL='https://gw/'\"\n",
                runs = runs.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        Spec {
            tunnel: "acme".into(),
            display: "ACME".into(),
            gateway: "gw".into(),
            protocol: "anyconnect".into(),
            user: String::new(),
            auth_args: vec![],
            extra_args: vec![],
            user_agent: None,
            keyring: false,
            certificate_kept: false,
            openconnect: Some(fake),
            trusted: None,
            command: None,
        }
    }

    /// CI's way to the gateways (Cloudflare) sometimes stalls a sign-in
    /// that would have worked: it's asked once more.
    #[tokio::test]
    async fn a_sign_in_that_went_quiet_once_is_asked_once_more() {
        let dir = tempfile::tempdir().unwrap();
        let spec = stalling(dir.path(), 1);
        let signed = sign_in_within(spec, Passwords(&[]), Duration::from_secs(1)).await;
        assert!(signed.is_ok(), "{signed:?}");
    }

    /// Twice quiet is a failure: one more try never hides a gateway (or a
    /// question Crake doesn't recognise) that stays silent.
    #[tokio::test]
    #[should_panic(expected = "went quiet twice")]
    async fn a_sign_in_quiet_twice_fails() {
        let dir = tempfile::tempdir().unwrap();
        let spec = stalling(dir.path(), 2);
        let _ = sign_in_within(spec, Passwords(&[]), Duration::from_secs(1)).await;
    }
}
