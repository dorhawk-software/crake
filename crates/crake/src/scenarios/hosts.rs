//! The scenarios of what a person does with hosts: Undo and Redo, adding
//! a host or a name by hand, pins, Forget and Forget all, the never list,
//! and tunnel detail's list.

use std::net::IpAddr;
use std::time::{Duration, Instant};

use super::platform::{answers, way};
use super::{Up, WAIT};
use crake_proto::check::{Found, Way, When};

use crate::client::Command;
use crate::test_app::get;

const GIT: &str = "10.40.1.10";
const WIKI: (&str, &str) = ("wiki.acme.internal", "10.40.1.11");
const UNTOUCHED: &str = "10.40.1.12";
/// ACME's hosts' network, for a pin.
const HOSTS_NET: &str = "10.40.1.0/24";
/// How long a change made from the app gets to reach the system.
const APPLIED: Duration = Duration::from_secs(10);

/// Until `ip` goes through the tunnel (`through`) or not.
async fn until_way(up: &Up, ip: &str, through: bool) {
    let end = Instant::now() + APPLIED;
    loop {
        let now = way(ip);
        if (now == up.device) == through {
            return;
        }
        assert!(
            Instant::now() < end,
            "{ip} goes {now:?}, {} {}",
            if through {
                "not through"
            } else {
                "still through"
            },
            up.device
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// GIT learned by probing, as a person's first visit learns it.
async fn learn_git(up: &Up) {
    let end = Instant::now() + WAIT;
    while !answers(GIT).await {
        assert!(
            Instant::now() < end,
            "{GIT} never answered through the tunnel"
        );
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    until_way(up, GIT, true).await;
}

/// Even an older client cannot change a route using a delayed decision.
pub(crate) async fn legacy_undo_and_redo_keep_the_route(up: &mut Up) {
    learn_git(up).await;
    for action in [Command::Undo, Command::Redo] {
        up.app.model.failed = None;
        up.app.send(action(up.name.into(), vec![GIT.into()]));
        up.wait_for("action refused", |m| {
            m.failed
                .as_ref()
                .is_some_and(|(why, _)| why == crake_proto::route_actions_paused())
        })
        .await;
        assert_eq!(way(GIT), up.device, "{GIT} changed route");
        assert!(answers(GIT).await, "{GIT} after refusal");
    }
}

/// A host added by hand (tunnel detail's "Add a host") goes through at
/// once, before anyone connects to it.
pub(crate) async fn a_host_added_by_hand_goes_through(up: &mut Up) {
    up.app.send(Command::Add(up.name.into(), UNTOUCHED.into()));
    until_way(up, UNTOUCHED, true).await;
    assert!(answers(UNTOUCHED).await, "{UNTOUCHED} after adding it");
}

/// A name added by hand is asked of the tunnel's DNS, and its address
/// goes through until the name is forgotten.
pub(crate) async fn a_name_added_by_hand_goes_through(up: &mut Up) {
    let (name, at) = WIKI;
    up.app.send(Command::Add(up.name.into(), name.into()));
    until_way(up, at, true).await;
    assert!(answers(at).await, "{name} after adding it");
    up.app.send(Command::Forget(up.name.into(), name.into()));
    until_way(up, at, false).await;
}

/// A short name ("git", typed on its own as in http://git/) ACME's DNS
/// knows under its domain: Crake asks which tunnel's it means; chosen, it
/// is ACME's git.acme.internal, through the tunnel, until forgotten.
pub(crate) async fn a_short_name_means_the_tunnels_once_chosen(up: &mut Up) {
    const SHORT: &str = "git";
    const FULL: &str = "git.acme.internal";
    assert!(
        super::platform::look_up(SHORT).await.is_empty(),
        "{SHORT} before"
    );
    let name = up.name;
    // Typed again until it's asked about, as a person would: the first
    // look may come before the system takes the tunnel's suffix (Windows).
    let asked = |m: &crate::model::Model| {
        m.log.iter().any(|e| {
            e.short
                .as_ref()
                .is_some_and(|s| s.name == SHORT && s.full == [(name.to_owned(), FULL.to_owned())])
        })
    };
    let end = Instant::now() + WAIT;
    while !asked(&up.app.model) {
        if Instant::now() > end {
            up.fail("never saw the question about git").await;
        }
        let _ = super::platform::look_up(SHORT).await;
        up.app.settle(Duration::from_millis(500)).await;
    }
    up.app.send(Command::UseShortName(
        name.into(),
        SHORT.into(),
        FULL.into(),
    ));
    up.wait_for("the choice", |m| {
        m.log
            .iter()
            .any(|e| e.message == "git is git.acme.internal now.")
    })
    .await;
    let end = Instant::now() + APPLIED;
    loop {
        let found = super::platform::look_up(SHORT).await;
        if found.iter().map(ToString::to_string).eq([GIT.to_owned()]) {
            break;
        }
        if Instant::now() > end {
            up.fail(&format!("{SHORT} once chosen: {found:?}")).await;
        }
        up.app.settle(Duration::from_millis(500)).await;
    }
    until_way(up, GIT, true).await;
    assert!(answers(GIT).await, "{SHORT} through {}", up.label);
    up.app.send(Command::Forget(name.into(), SHORT.into()));
    up.wait_for("forgotten", |m| {
        m.log.iter().any(|e| e.message == "Forgot git.")
    })
    .await;
    assert!(
        super::platform::look_up(SHORT).await.is_empty(),
        "{SHORT} forgotten"
    );
}

/// A learned host stays on the tunnel when it's pinned, and when it's
/// unpinned (learned again then).
pub(crate) async fn a_learned_host_stays_through_pin_and_unpin(up: &mut Up) {
    learn_git(up).await;
    up.app.send(Command::Pin(up.name.into(), vec![GIT.into()]));
    until_logged(up, &format!("Pinned {GIT} to")).await;
    assert_eq!(way(GIT), up.device, "{GIT} once pinned");
    up.app.send(Command::Unpin(up.name.into(), GIT.into()));
    until_logged(up, &format!("Unpinned {GIT} from")).await;
    assert_eq!(way(GIT), up.device, "{GIT} once unpinned");
}

/// Until Crake has logged something that starts with `message`.
async fn until_logged(up: &mut Up, message: &str) {
    up.wait_for(message, |m| {
        m.log.iter().any(|e| e.message.starts_with(message))
    })
    .await;
}

/// A pinned network goes through as a whole; unpinned, it doesn't.
pub(crate) async fn a_pinned_network_goes_through_until_unpinned(up: &mut Up) {
    up.app
        .send(Command::Pin(up.name.into(), vec![HOSTS_NET.into()]));
    until_way(up, UNTOUCHED, true).await;
    assert!(
        answers(UNTOUCHED).await,
        "{UNTOUCHED} in the pinned network"
    );
    up.app
        .send(Command::Unpin(up.name.into(), HOSTS_NET.into()));
    until_way(up, UNTOUCHED, false).await;
}

/// Forgetting a learned host sends it direct again.
pub(crate) async fn forgetting_a_host_sends_it_direct(up: &mut Up) {
    learn_git(up).await;
    up.app.send(Command::Forget(up.name.into(), GIT.into()));
    until_way(up, GIT, false).await;
}

/// Forget all (tunnel detail's Learned tab) empties what was learned and
/// keeps what's pinned.
pub(crate) async fn forget_all_keeps_the_pins(up: &mut Up) {
    up.app
        .send(Command::Pin(up.name.into(), vec![UNTOUCHED.into()]));
    until_way(up, UNTOUCHED, true).await;
    learn_git(up).await;
    up.app.send(Command::ForgetLearned(up.name.into()));
    until_way(up, GIT, false).await;
    assert_eq!(way(UNTOUCHED), up.device, "the pin stays");
}

/// A host on the never list isn't learned, however it answers through
/// the tunnel.
pub(crate) async fn the_never_list_keeps_a_host_direct(up: &mut Up) {
    up.app.send(Command::SetSetting("never".into(), GIT.into()));
    up.app
        .until("the never list", |m| {
            m.settings.get("never").map(String::as_str) == Some(GIT)
        })
        .await;
    for _ in 0..2 {
        let tried = tokio::task::spawn_blocking(|| get(GIT, Duration::from_secs(6)))
            .await
            .unwrap();
        assert!(tried.is_err(), "{GIT} answered while on the never list");
    }
    assert_ne!(way(GIT), up.device, "{GIT} was learned");
}

/// Put on the never list, a host already going through the tunnel, learned
/// or pinned, goes direct at once; the pin is kept, and works again once
/// the host is off the list (issue #35).
pub(crate) async fn the_never_list_wins_over_what_goes_through(up: &mut Up) {
    learn_git(up).await;
    up.app
        .send(Command::Pin(up.name.into(), vec![UNTOUCHED.into()]));
    until_way(up, UNTOUCHED, true).await;
    let both = format!("{GIT}\n{UNTOUCHED}");
    up.app.send(Command::SetSetting("never".into(), both));
    until_way(up, GIT, false).await;
    until_way(up, UNTOUCHED, false).await;
    up.app
        .send(Command::SetSetting("never".into(), String::new()));
    until_way(up, UNTOUCHED, true).await;
}

/// Tunnel detail's list: hosts learned by probing and by name, each as
/// learned.
pub(crate) async fn tunnel_detail_lists_what_was_learned(up: &mut Up) {
    learn_git(up).await;
    let (name, at) = WIKI;
    assert!(!super::platform::look_up(name).await.is_empty(), "{name}");
    until_way(up, at, true).await;
    let tunnel = up.name;
    up.app.send(Command::Hosts(tunnel.into()));
    up.app
        .within(WAIT, "both hosts in the list", |m| {
            m.host_rows.get(tunnel).is_some_and(|rows| {
                [GIT, at].iter().all(|h| {
                    rows.iter()
                        .any(|r| r.target == *h && r.kind == crate::model::RowKind::Learned)
                })
            })
        })
        .await;
}

/// One address, two names, both asked of the tunnel's DNS: tunnel detail's
/// one row says both (issue #38). The second is any name under the first:
/// the test gateways' DNS answers it alike.
pub(crate) async fn a_hosts_row_says_every_name_at_its_address(up: &mut Up) {
    let names = ["git.acme.internal", "code.git.acme.internal"];
    for name in names {
        assert!(!super::platform::look_up(name).await.is_empty(), "{name}");
    }
    until_way(up, GIT, true).await;
    let tunnel = up.name;
    up.app.send(Command::Hosts(tunnel.into()));
    up.app
        .within(WAIT, "both names in its row", |m| {
            let mut rows = m.host_rows.get(tunnel).into_iter().flatten();
            rows.any(|row| {
                let said: Vec<_> = row.name.iter().chain(&row.also).collect();
                // practices-allow types: the address as craked sends it
                row.target == GIT && names.iter().all(|name| said.contains(&&(*name).to_owned()))
            })
        })
        .await;
}

/// "Check a host" only looks: one not routed yet is found through the
/// tunnel and said to go there once it's opened, and nothing is learned or
/// logged; opened, it's learned as ever (issue #39). On Linux the check's
/// own connections pass the first-SYN race and the probing, which learn
/// what answers through a tunnel.
pub(crate) async fn checking_a_host_changes_nothing(up: &mut Up) {
    let began = jiff::Timestamp::now();
    let (reply, answer) = async_channel::bounded(1);
    up.app.send(Command::Check(format!("{GIT}:80"), reply));
    let check = tokio::time::timeout(WAIT, answer.recv())
        .await
        .expect("an answer in time")
        .expect("craked's answer")
        .expect("an address is checked");
    assert!(
        matches!(check.found, Found::Goes(Way::Through(_), When::Opened)),
        "{check:?}"
    );
    // Longer than any probe waits.
    up.app.settle(Duration::from_secs(6)).await;
    assert_ne!(way(GIT), up.device, "the check learned {GIT}");
    // Since then only: on Windows and a Mac the service and its log stay
    // from one scenario to the next, and most of them learn git.
    let logged = up.app.model.log.iter().find(|e| {
        let at: jiff::Timestamp = e.ts.parse().expect("craked's time");
        at >= began && e.message.contains(GIT)
    });
    assert!(logged.is_none(), "the check was logged: {logged:?}");
    learn_git(up).await;
}

/// Traffic lists a connection to a host through the tunnel, with its way
/// (the user's Mac, 2026-12-01: a tunnel's speed moved, no hosts under it).
pub(crate) async fn traffic_lists_a_host_through_the_tunnel(up: &mut Up) {
    learn_git(up).await;
    let _open = tokio::net::TcpStream::connect((GIT, 80))
        .await
        .expect("git through the tunnel");
    let (tunnel, at) = (up.name, GIT.parse::<IpAddr>().expect("an address"));
    let listed = |m: &crate::model::Model| {
        m.live.rates.iter().any(|r| {
            r.connections
                .iter()
                .any(|(c, _)| c.dst == at && c.tunnel.as_deref() == Some(tunnel))
        })
    };
    let end = Instant::now() + WAIT;
    while !listed(&up.app.model) {
        if Instant::now() > end {
            up.fail("git never in Traffic, through the tunnel").await;
        }
        up.app.send(Command::Live);
        up.app.settle(Duration::from_secs(1)).await;
    }
}
