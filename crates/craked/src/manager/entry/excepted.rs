// "Never send through Nordbank": a tunnel's own list of what never goes
// through it (issue #36). It does there what Settings' list does
// everywhere (`never`).

use super::*;
use crate::added::What;
use crate::own::{Mode, OwnTunnel};

const LEFT_OUT: &str = "status.nordbank.example";

/// A tunnel of the app's set to "Only what I list", up.
struct Nordbank {
    _dir: tempfile::TempDir,
    m: Arc<Manager>,
    own: OwnTunnel,
}

impl Nordbank {
    async fn up() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let m = manager(dir.path());
        let mut own: OwnTunnel = serde_json::from_str(
            r#"{"name": "", "display_name": "Nordbank", "gateway": "vpn.nordbank.example",
                "protocol": "anyconnect", "mode": "list", "list": ["**.nordbank.example"]}"#,
        )
        .unwrap();
        own.name = m.add_tunnel(&own.to_map().into_iter().collect()).unwrap();
        set(&m.tunnels, &own.name, TunnelState::Connected);
        m.set_routed(&own.name, true);
        Self { _dir: dir, m, own }
    }

    async fn leaves_out(&mut self, items: &[What]) {
        self.own.except = items.iter().map(ToString::to_string).collect();
        self.saved().await;
    }

    async fn saved(&self) {
        let fields = self.own.to_map().into_iter().collect();
        self.m.update_tunnel(&self.own.name, &fields).await.unwrap();
    }

    fn learned(&self) -> usize {
        let mut store = self.m.hosts.lock().unwrap();
        store.tunnel(&self.own.name).learned.len()
    }

    /// Whether what its DNS says about `host` sends it through.
    async fn takes(&self, host: What) -> bool {
        let before = self.learned();
        let answer = Answer {
            name: host.to_string(),
            addrs: vec![HOST.parse().unwrap()],
        };
        self.m
            .learn_answer(&self.own.name, &answer, Why::PublicFailed)
            .await;
        self.learned() > before
    }

    fn pins(&self) -> usize {
        self.m.pins(&self.own.name).unwrap().len()
    }

    /// What the log says before the last line, "Changed Nordbank.".
    fn said(&self) -> crake_proto::LogEntry {
        self.m.log.recent(2).swap_remove(0)
    }
}

fn left_out() -> What {
    LEFT_OUT.parse().unwrap()
}

#[tokio::test]
async fn a_name_left_out_stays_direct() {
    let mut bank = Nordbank::up().await;
    bank.leaves_out(&[left_out()]).await;
    assert!(!bank.takes(left_out()).await);
    assert!(bank.takes("git.nordbank.example".parse().unwrap()).await);
}

/// Learned before it was left out, it goes direct at once, and the log
/// says whose list has it.
#[tokio::test]
async fn a_learned_host_leaves_when_its_left_out() {
    let mut bank = Nordbank::up().await;
    assert!(bank.takes(left_out()).await);
    bank.leaves_out(&[left_out()]).await;
    assert_eq!(bank.learned(), 0);
    let said = bank.said();
    assert_eq!(said.message, format!("Stopped sending {LEFT_OUT} through Nordbank."));
    let why = "It’s on your list of what never goes through Nordbank (Edit, Routing).";
    assert_eq!(said.reason.as_deref(), Some(why));
}

/// It holds for that tunnel alone, and for what's added there by hand.
#[tokio::test]
async fn it_holds_for_its_tunnel_alone() {
    let mut bank = Nordbank::up().await;
    bank.leaves_out(&[left_out(), HOST.parse().unwrap()]).await;
    let why = bank.m.add(&bank.own.name, &left_out()).await.unwrap_err().to_string();
    let list = "is on your list of what never goes through Nordbank (Edit, Routing).";
    assert_eq!(why, format!("{LEFT_OUT} {list}"));
    let why = bank.m.pin(&bank.own.name, HOST).await.unwrap_err().to_string();
    assert_eq!(why, format!("{HOST} {list}"));
    set(&bank.m.tunnels, "nordbank", TunnelState::Connected);
    bank.m.set_routed("nordbank", true);
    bank.m.pin("nordbank", HOST).await.unwrap();
    bank.m.add("nordbank", &left_out()).await.unwrap();
}

/// A pin waits while it's left out, and works again once it isn't: also
/// when the tunnel is set to something with no such list.
#[tokio::test]
async fn a_pin_waits_while_its_left_out() {
    let mut bank = Nordbank::up().await;
    bank.m.pin(&bank.own.name, HOST).await.unwrap();
    bank.leaves_out(&[HOST.parse().unwrap()]).await;
    assert_eq!(bank.pins(), 0);
    bank.own.mode = Mode::Learn;
    bank.saved().await;
    assert_eq!(bank.pins(), 1);
    let said = bank.said();
    assert_eq!(said.message, format!("Sending {HOST} through Nordbank again."));
}

/// Though its domain is the tunnel's, public DNS is asked about it.
#[tokio::test]
async fn public_dns_is_asked_about_a_name_left_out() {
    let mut bank = Nordbank::up().await;
    bank.leaves_out(&[left_out()]).await;
    let device = "utun9";
    let mut map = bank.m.tunnels.lock().unwrap();
    map.get_mut(&bank.own.name).unwrap().info = Some(TunnelInfo {
        device: device.into(),
        ..TunnelInfo::default()
    });
    drop(map);
    assert!(bank.m.goes_around(device, LEFT_OUT));
    assert!(!bank.m.goes_around(device, "git.nordbank.example"));
}

/// Tried while no tunnel might take it, a host is tried again as soon as
/// one may: not ten minutes later (found 2026-12-31 by the scenario
/// `a_host_left_out_goes_direct`).
#[tokio::test]
async fn a_host_tried_while_left_out_is_tried_again() {
    let mut bank = Nordbank::up().await;
    bank.leaves_out(&[left_out()]).await;
    let host = HOST.parse().unwrap();
    bank.m.probed.lock().unwrap().insert(host, Instant::now());
    bank.leaves_out(&[]).await;
    assert!(!bank.m.probed.lock().unwrap().contains_key(&host));
}
