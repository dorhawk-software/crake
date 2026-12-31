//! What you add by hand (`manager/added.rs`): a name's addresses go through
//! the tunnel whatever they become, every name under `*.one`, an address
//! and a network, until they're forgotten. A fake `openconnect`, no
//! network changes.

#![cfg(unix)]

use std::net::IpAddr;

use crake_proto::TunnelState;
use craked::added::What;
use craked::config::Config;
use craked::hook_server;
use craked::manager::Manager;
use craked::own::OwnTunnel;
use hickory_proto::op::{Message, OpCode, Query, ResponseCode};
use hickory_proto::rr::{Name, RData, Record, RecordType};

#[path = "common/manager.rs"]
mod manager;
#[path = "common/script.rs"]
mod script;
use manager::{setup, wait_for};

/// Its DNS never answers; the gateway gives no IPv6 address.
const FAKE: &str = r#"#!/bin/sh
HOOK="$CRAKE_TEST_HOOK"
export TUNDEV=$DEVICE INTERNAL_IP4_ADDRESS=10.40.1.7 INTERNAL_IP4_NETMASK=255.255.255.0 \
  INTERNAL_IP4_DNS="10.40.0.2" CISCO_DEF_DOMAIN=acme.internal
trap 'reason=disconnect "$HOOK"; exit 0' TERM
reason=pre-init "$HOOK" || exit 1
reason=connect "$HOOK" || exit 1
while :; do sleep 0.1; done
"#;

/// The tunnel's device, as openconnect names it.
const DEVICE: &str = if cfg!(target_os = "macos") {
    "utun99"
} else {
    "crake-acme"
};

const TTL: u32 = 60;

fn what(text: &str) -> What {
    text.parse().unwrap()
}

/// A public answer: the name's records of the first one's type.
fn public(name: &str, records: &[RData]) -> Vec<u8> {
    let name = Name::from_ascii(name).unwrap();
    let qtype = records
        .first()
        .map_or(RecordType::HTTPS, RData::record_type);
    let mut m = Message::response(7, OpCode::Query);
    m.metadata.response_code = ResponseCode::NoError;
    m.add_query(Query::query(name.clone(), qtype));
    for r in records {
        m.add_answer(Record::from_rdata(name.clone(), TTL, r.clone()));
    }
    m.to_vec().unwrap()
}

fn record(addr: &str) -> RData {
    match addr.parse::<IpAddr>().unwrap() {
        IpAddr::V4(a) => RData::A(a.into()),
        IpAddr::V6(a) => RData::AAAA(a.into()),
    }
}

/// How many addresses a thing you added has.
fn addresses(mgr: &Manager, text: &str) -> usize {
    let rows = mgr.added("acme");
    rows.iter()
        .find(|r| r.what == what(text))
        .and_then(|r| r.addresses)
        .unwrap()
}

async fn refused(mgr: &Manager, text: &str) -> String {
    let refused = mgr.add("acme", &what(text)).await.unwrap_err();
    format!("{refused:#}")
}

/// Public DNS answers with `addr` for `name`, and the app gets the answer.
async fn answered(mgr: &Manager, name: &str, addr: &str) {
    let payload = public(name, &[record(addr)]);
    assert_eq!(mgr.rescue_answer(&payload).await, None, "{name} {addr}");
}

/// ACME, up, as long as the test keeps it.
struct Up {
    mgr: std::sync::Arc<Manager>,
    _hook: Box<dyn std::any::Any>,
}

async fn up(dir: &tempfile::TempDir) -> Up {
    start(setup(dir.path(), &FAKE.replace("$DEVICE", DEVICE))).await
}

async fn start(cfg: Config) -> Up {
    let socket = cfg.hook_socket.clone();
    let mgr = Manager::new(cfg).unwrap();
    let hook = hook_server::serve(std::sync::Arc::clone(&mgr), &socket).unwrap();
    mgr.connect("acme").unwrap();
    wait_for(&mgr, "acme", TunnelState::Connected).await;
    Up {
        mgr,
        _hook: Box::new(hook),
    }
}

#[tokio::test]
async fn an_added_name_keeps_its_tunnel_whatever_its_addresses_become() {
    let dir = tempfile::tempdir().unwrap();
    let up = up(&dir).await;
    let mgr = &*up.mgr;
    let said = mgr
        .add("acme", &what("dev.nordbank.example"))
        .await
        .unwrap();
    assert_eq!(said, "Added dev.nordbank.example to ACME.");
    assert_eq!(addresses(mgr, "dev.nordbank.example"), 0, "no address yet");
    for addr in ["203.0.113.98", "203.0.113.99", "203.0.113.99"] {
        answered(mgr, "dev.nordbank.example", addr).await;
    }
    assert_eq!(addresses(mgr, "dev.nordbank.example"), 2);
    // Its addresses aren't rows of their own, and it's one host in a count.
    assert_eq!(mgr.hosts("acme").await.unwrap().len(), 0);
    assert_eq!(mgr.get("acme").unwrap().hosts, 1);
    // Another name at a public address is no one's to follow.
    answered(mgr, "www.nordbank.example", "203.0.113.80").await;
    assert_eq!(mgr.hosts("acme").await.unwrap().len(), 0);

    // The tunnel has no IPv6: the name's other addresses aren't given out.
    for around in [
        public("dev.nordbank.example", &[record("2001:db8::9")]),
        public("dev.nordbank.example", &[]),
    ] {
        let instead = mgr.rescue_answer(&around).await.expect("held back");
        assert!(Message::from_vec(&instead).unwrap().answers.is_empty());
    }

    // Forget all keeps it, and so does a restart of craked.
    mgr.add_host("acme", "10.40.0.5").await.unwrap();
    mgr.forget_learned("acme").await.unwrap();
    assert_eq!(addresses(mgr, "dev.nordbank.example"), 2);
    let said = mgr.forget("acme", "dev.nordbank.example").await.unwrap();
    assert_eq!(said, "Stopped sending dev.nordbank.example through ACME.");
    assert!(mgr.added("acme").is_empty());
    assert_eq!(mgr.get("acme").unwrap().hosts, 0);
    answered(mgr, "dev.nordbank.example", "203.0.113.98").await;
    assert_eq!(mgr.get("acme").unwrap().hosts, 0);

    // An old action cannot revive a name or remove a later addition.
    assert!(mgr.redo("acme", &["dev.nordbank.example"]).await.is_err());
    assert!(mgr.added("acme").is_empty());
    mgr.add("acme", &what("dev.nordbank.example"))
        .await
        .unwrap();
    assert!(mgr.undo("acme", &["dev.nordbank.example"]).await.is_err());
    assert_eq!(mgr.added("acme").len(), 1);
}

#[tokio::test]
async fn two_stars_take_every_name_and_what_another_has_stays() {
    let dir = tempfile::tempdir().unwrap();
    let up = up(&dir).await;
    let mgr = &*up.mgr;
    mgr.add("acme", &what("**.nordbank.example")).await.unwrap();
    mgr.add("acme", &what("a.nordbank.example")).await.unwrap();
    answered(mgr, "a.nordbank.example", "203.0.113.1").await;
    answered(mgr, "b.c.nordbank.example", "203.0.113.2").await;
    answered(mgr, "nordbank.example", "203.0.113.3").await;
    answered(mgr, "nordbank.example.org", "203.0.113.4").await;
    assert_eq!(addresses(mgr, "a.nordbank.example"), 1);
    assert_eq!(
        addresses(mgr, "**.nordbank.example"),
        3,
        "a's and itself too"
    );
    assert_eq!(mgr.get("acme").unwrap().hosts, 2, "the two added");
    // What another thing you added has stays.
    mgr.forget("acme", "**.nordbank.example").await.unwrap();
    assert_eq!(addresses(mgr, "a.nordbank.example"), 1);

    assert_eq!(
        refused(mgr, "a.nordbank.example").await,
        "a.nordbank.example already goes through ACME."
    );
    // The list of what never goes through a tunnel wins.
    mgr.set_setting("never", "**.globex.example").await.unwrap();
    assert!(
        refused(mgr, "git.globex.example")
            .await
            .starts_with("git.globex.example is on your list of what never goes")
    );
    mgr.add("acme", &what("*.example.org")).await.unwrap();
    mgr.set_setting("never", "www.example.org").await.unwrap();
    answered(mgr, "www.example.org", "203.0.113.7").await;
    assert_eq!(addresses(mgr, "*.example.org"), 0);
}

/// A pattern (`*ppt*.nordbank.example`): a `*` stands for one part, or
/// letters within one, so a name one part deeper isn't taken; `**.` in
/// front takes those, and the ones that fit, too.
#[tokio::test]
async fn a_pattern_takes_the_names_it_fits_and_no_deeper() {
    let dir = tempfile::tempdir().unwrap();
    let up = up(&dir).await;
    let mgr = &*up.mgr;
    mgr.add("acme", &what("*ppt*.nordbank.example"))
        .await
        .unwrap();
    answered(mgr, "ppt-portal.nordbank.example", "203.0.113.11").await;
    answered(mgr, "myppt2.nordbank.example", "203.0.113.12").await;
    answered(mgr, "api.ppt-portal.nordbank.example", "203.0.113.13").await;
    answered(mgr, "www.nordbank.example", "203.0.113.14").await;
    assert_eq!(addresses(mgr, "*ppt*.nordbank.example"), 2, "not deeper");
    mgr.add("acme", &what("**.*ppt*.nordbank.example"))
        .await
        .unwrap();
    answered(mgr, "api.ppt-portal.nordbank.example", "203.0.113.13").await;
    answered(mgr, "ppt-portal.nordbank.example", "203.0.113.11").await;
    // myppt2's address too, which it already had.
    assert_eq!(addresses(mgr, "**.*ppt*.nordbank.example"), 3);
    // Each thing added that fits a name has its addresses; one star in
    // front is one part.
    mgr.add("acme", &what("*.nordbank.example")).await.unwrap();
    answered(mgr, "ppt-test.nordbank.example", "203.0.113.15").await;
    answered(mgr, "www.nordbank.example", "203.0.113.14").await;
    assert_eq!(addresses(mgr, "*ppt*.nordbank.example"), 3);
    assert_eq!(
        addresses(mgr, "*.nordbank.example"),
        4,
        "every name one part under it, not api.ppt-portal's"
    );
    assert_eq!(
        "*ppt*.example".parse::<What>().unwrap_err().to_string(),
        "*ppt*.example covers too much. Use a company\u{2019}s own domain, like **.acme.example."
    );
    assert_eq!(
        refused(mgr, "*ppt*.nordbank.example").await,
        "*ppt*.nordbank.example already goes through ACME."
    );
    // Kept as written, and forgotten as written.
    assert_eq!(
        mgr.forget("acme", "*PPT*.nordbank.example").await.unwrap(),
        "Stopped sending *ppt*.nordbank.example through ACME."
    );
}

#[tokio::test]
async fn an_address_and_a_network_stay_until_forgotten() {
    let dir = tempfile::tempdir().unwrap();
    let mgr = Manager::new(setup(dir.path(), &FAKE.replace("$DEVICE", DEVICE))).unwrap();
    // With the tunnel off too.
    for text in ["10.40.1.20", "10.60.0.0/16", "dev.nordbank.example"] {
        mgr.add("acme", &what(text)).await.unwrap();
    }
    let rows = mgr.added("acme");
    let named: Vec<String> = rows.iter().map(|r| r.what.to_string()).collect();
    assert_eq!(
        named,
        ["dev.nordbank.example", "10.60.0.0/16", "10.40.1.20"],
        "the newest first"
    );
    assert!(mgr.hosts("acme").await.unwrap().is_empty());
    assert_eq!(mgr.get("acme").unwrap().hosts, 3);
    // A public name goes direct while its tunnel is off.
    answered(&mgr, "dev.nordbank.example", "203.0.113.98").await;
    assert_eq!(addresses(&mgr, "dev.nordbank.example"), 0);
    for text in ["10.40.1.20", "10.60.0.0/16"] {
        mgr.forget("acme", text).await.unwrap();
    }
    assert_eq!(mgr.get("acme").unwrap().hosts, 1);
    assert_eq!(
        format!(
            "{:#}",
            mgr.forget("acme", "git.acme.internal").await.unwrap_err()
        ),
        "git.acme.internal isn't sent through ACME."
    );
    // Kept in the state file.
    drop(mgr);
    let mgr = Manager::new(setup(dir.path(), &FAKE.replace("$DEVICE", DEVICE))).unwrap();
    assert_eq!(mgr.added("acme").len(), 1);
}

#[tokio::test]
async fn rows_a_name_already_has_become_part_of_it() {
    let dir = tempfile::tempdir().unwrap();
    let up = up(&dir).await;
    let mgr = &*up.mgr;
    let answer = |name: &str, addr: &str| craked::dns::Answer {
        name: name.to_owned(),
        addrs: vec![addr.parse().unwrap()],
    };
    for (name, addr) in [
        ("git.acme.internal", "10.40.0.5"),
        ("wiki.acme.internal", "10.40.0.6"),
    ] {
        mgr.learn_from_dns("acme", answer(name, addr)).await;
    }
    mgr.pin("acme", "10.40.0.6").await.unwrap();
    assert_eq!(mgr.hosts("acme").await.unwrap().len(), 2);
    mgr.add("acme", &what("*.acme.internal")).await.unwrap();
    assert_eq!(addresses(mgr, "*.acme.internal"), 2);
    assert!(mgr.hosts("acme").await.unwrap().is_empty());
    assert_eq!(mgr.get("acme").unwrap().hosts, 1);
    // What the tunnel's DNS answers is followed too.
    mgr.learn_from_dns("acme", answer("ci.acme.internal", "10.40.0.7"))
        .await;
    assert_eq!(addresses(mgr, "*.acme.internal"), 3);
}

/// "Only what I list" binds what Crake learns, not what you add: only IT's
/// scope does (CI, 2026-12-01: an address and a name were refused).
#[tokio::test]
async fn your_own_list_doesnt_refuse_what_you_add() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = setup(dir.path(), &FAKE.replace("$DEVICE", DEVICE));
    cfg.tunnels[0].own = Some(
        serde_json::from_value::<OwnTunnel>(serde_json::json!({
            "name": "acme",
            "display_name": "ACME",
            "gateway": "vpn.acme.example",
            "protocol": "anyconnect",
            "mode": "list",
            "list": ["wiki.acme.internal"],
        }))
        .unwrap(),
    );
    let up = start(cfg).await;
    let mgr = &*up.mgr;
    for text in ["10.40.1.12", "10.41.0.0/16", "dev.nordbank.example"] {
        mgr.add("acme", &what(text)).await.unwrap();
    }
    mgr.add("acme", &what("*.acme.internal")).await.unwrap();
    answered(mgr, "dev.nordbank.example", "203.0.113.98").await;
    answered(mgr, "git.acme.internal", "203.0.113.99").await;
    assert_eq!(addresses(mgr, "dev.nordbank.example"), 1);
    assert_eq!(addresses(mgr, "*.acme.internal"), 1);
    // What it doesn't list is still not learned.
    let other = craked::dns::Answer {
        name: "www.example.org".to_owned(),
        addrs: vec!["203.0.113.80".parse().unwrap()],
    };
    mgr.learn_from_dns("acme", other).await;
    assert_eq!(mgr.hosts("acme").await.unwrap().len(), 0);
}

/// What 0.19.1 wrote with one star in front (`*.nordbank.example`, any
/// depth then) is rewritten once as `**.` and keeps taking what it took;
/// what is written after that with one star is one part (2026-12-02).
#[tokio::test]
async fn what_was_written_with_one_star_in_front_takes_what_it_took() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = setup(dir.path(), &FAKE.replace("$DEVICE", DEVICE));
    // As 0.19.1 kept them: the host store, Settings, the app's tunnels.
    let at = serde_json::to_value(std::time::SystemTime::UNIX_EPOCH).unwrap();
    let store = serde_json::json!({
        "acme": { "added": [{ "what": "*.nordbank.example", "at": at, "addrs": [] }] }
    });
    std::fs::write(&cfg.state_path, store.to_string()).unwrap();
    let mut settings = craked::settings::Settings::defaults(&cfg);
    settings.never = vec!["*.globex.example".into()];
    settings.save(&craked::settings::path_for(&cfg.state_path));
    let own = serde_json::json!([{
        "name": "initech", "display_name": "Initech", "gateway": "vpn.initech.example",
        "protocol": "anyconnect", "mode": "list", "list": ["*.initech.example"],
    }]);
    let tunnels = craked::own::path_for(&cfg.state_path);
    std::fs::write(&tunnels, own.to_string()).unwrap();

    let up = start(cfg.clone()).await;
    let mgr = &*up.mgr;
    answered(mgr, "a.b.nordbank.example", "203.0.113.21").await;
    assert_eq!(
        addresses(mgr, "**.nordbank.example"),
        1,
        "any depth, as before"
    );
    assert!(
        refused(mgr, "x.y.globex.example")
            .await
            .starts_with("x.y.globex.example is on your list of what never goes"),
        "the never list too"
    );
    let list = &craked::own::load(&tunnels)[0].list;
    assert_eq!(list, &["**.initech.example".to_owned()]);

    // Once: one star written now is one part, and stays.
    mgr.add("acme", &what("*.acme.example")).await.unwrap();
    craked::stars::rewrite_once(&cfg);
    assert!(
        mgr.added("acme")
            .iter()
            .any(|r| r.what == what("*.acme.example"))
    );
    let store = std::fs::read_to_string(&cfg.state_path).unwrap();
    assert!(store.contains("\"*.acme.example\""), "{store}");
}

/// IT's profile isn't Crake's to rewrite: one that still says
/// `*.acme.internal` now takes one part, and the log says so once, with
/// what IT can write instead (the user, 2026-12-02: "Log it once").
#[tokio::test]
async fn an_it_profile_with_one_star_in_front_is_told_once_in_the_log() {
    use craked::pattern::Entry;
    use craked::policy::{Learning, Managed};
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = setup(dir.path(), &FAKE.replace("$DEVICE", DEVICE));
    let names = [
        "*.acme.internal",
        "**.globex.internal",
        "*ppt*.acme.internal",
    ];
    cfg.tunnels[0].managed = Some(Managed {
        file: "acme.toml".into(),
        organisation: "ACME IT".to_owned(),
        learning: Learning::Only {
            names: names.iter().map(|n| Entry::read(n).unwrap()).collect(),
            nets: Vec::new(),
            except: Default::default(),
        },
        sign_in: None,
    });
    let up = start(cfg).await;
    let said: Vec<String> = up
        .mgr
        .log()
        .recent(100)
        .into_iter()
        .map(|e| e.message)
        .filter(|m| m.contains("profile"))
        .collect();
    assert_eq!(
        said,
        [
            "ACME IT\u{2019}s profile for ACME says *.acme.internal, which now takes one part of a \
          name: names like api.acme.internal, not eu.api.acme.internal. For every name under \
          acme.internal, ACME IT can write **.acme.internal."
        ]
    );
}
