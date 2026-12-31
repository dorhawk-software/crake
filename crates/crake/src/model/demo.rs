//! The design's sample data, for CRAKE_DEMO: the panel, tunnel detail and
//! the log, as in design/screens.

use std::time::Duration;

use crake_proto::line::{Direct, Outage, Race};

use super::*;

// literal: the design's sample data (design/screens), for CRAKE_DEMO
/// The design's sample (design/screens/tray-panel.html), for `CRAKE_DEMO=1`:
/// a panel to compare with the screen, with no craked needed.
pub fn demo() -> Model {
    let now = jiff::Timestamp::now();
    let at = |mins_ago: i64| {
        now.checked_sub(jiff::SignedDuration::from_mins(mins_ago))
            .unwrap_or(now)
            .to_string()
    };
    let entry =
        |mins: i64, kind: LogKind, tunnel: &str, msg: &str, why: &str, hosts: &[&str]| LogEntry {
            ts: at(mins),
            kind,
            tunnel: Some(tunnel.into()),
            message: msg.into(),
            reason: Some(why.into()),
            hosts: hosts.iter().map(|h| h.to_string()).collect(),
            others: Vec::new(),
            short: None,
            race: None,
            outage: None,
        };
    let tunnel = |name: &str, display: &str, state: &str, hosts: u32| Tunnel {
        name: name.into(),
        display: display.into(),
        state: state.into(),
        hosts,
        address: String::new(),
        ..Default::default()
    };
    // A3.1's minute series, in steps of 0.4 MB.
    let minute = now.as_second() as u64 / 60;
    let traffic = [
        3u64, 5, 4, 7, 5, 4, 6, 3, 7, 11, 15, 9, 13, 22, 17, 12, 24, 16, 19, 10, 7, 12, 6, 5, 3, 6,
        4, 5, 9, 6, 3, 7, 13, 8, 6, 4, 7, 5, 4, 6, 12, 19, 13, 26, 17, 10, 18, 24, 12, 16, 8, 12,
        6, 5, 4, 8, 13, 17, 7, 5, 4,
    ]
    .into_iter()
    .enumerate()
    .map(|(i, volume)| (minute - 60 + i as u64, volume * 400_000))
    .collect();
    Model {
        reachable: Some(true),
        tunnels: vec![
            Tunnel {
                managed: true,
                policy: "ACME IT allows learning for **.acme.internal".into(),
                managed_file: "/etc/crake/managed.d/acme.toml".into(),
                learn: vec!["**.acme.internal".into(), "10.40.0.0/16".into()],
                dns_domains: vec!["acme.internal".into()],
                source: "managed".into(),
                organisation: "ACME IT".into(),
                gateway: "vpn.acme.example".into(),
                protocol: "anyconnect".into(),
                ..tunnel("acme", "ACME", "connected", 5)
            },
            Tunnel {
                dns_domains: vec!["nordbank.example".into()],
                source: "app".into(),
                gateway: "vpn.nordbank.example".into(),
                protocol: "gp".into(),
                split_include: vec!["172.22.0.0/16".into()],
                own: [
                    ("display_name", "Nordbank"),
                    ("gateway", "vpn.nordbank.example"),
                    ("protocol", "gp"),
                    ("sign_in", "browser"),
                    ("mode", "learn"),
                    ("forget_after_days", "7"),
                    ("keep_signed_in", "true"),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect(),
                ..tunnel("nord", "Nordbank", "connected", 2)
            },
            Tunnel {
                gateway: "vpn.globex.example".into(),
                protocol: "anyconnect".into(),
                auth_args: vec!["--certificate=/home/you/Downloads/globex.p12".into()],
                managed: true,
                policy: "Full tunnel required by Globex IT. Crake won\u{2019}t learn here.".into(),
                full_tunnel: true,
                managed_file: "/etc/crake/managed.d/globex.toml".into(),
                source: "managed".into(),
                organisation: "Globex IT".into(),
                ..tunnel("globex", "Globex", "off", 0)
            },
            Tunnel {
                source: "app".into(),
                gateway: "203.0.113.7".into(),
                protocol: "anyconnect".into(),
                own: [
                    ("display_name", "Home lab"),
                    ("gateway", "203.0.113.7"),
                    ("protocol", "anyconnect"),
                    ("sign_in", "password"),
                    ("user", "me"),
                    ("mode", "learn"),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect(),
                ..tunnel("home", "Home lab", "off", 3)
            },
        ],
        log: vec![
            entry(
                22,
                LogKind::LeftAlone,
                "acme",
                "Left 10.62.0.77 alone.",
                "No answer directly or through ACME.",
                &["10.62.0.77"],
            ),
            LogEntry {
                race: Some(crake_proto::line::Race {
                    direct: crake_proto::line::Direct::NoAnswer {
                        waited: std::time::Duration::from_secs(3),
                    },
                    through: std::time::Duration::from_millis(38),
                }),
                ..entry(
                    3,
                    LogKind::Routed,
                    "acme",
                    "Sent git.acme.internal through ACME.",
                    "No direct answer. ACME answered in 38\u{a0}ms.",
                    &["10.40.1.10"],
                )
            },
        ]
        .into_iter()
        // CRAKE_DEMO=busy: two more right next to it, to see a merged tick.
        .chain(
            (std::env::var("CRAKE_DEMO").as_deref() == Ok("busy"))
                .then(|| {
                    [
                        entry(
                            3,
                            LogKind::Routed,
                            "acme",
                            "Sent wiki.acme.internal through ACME.",
                            "Only ACME\u{2019}s DNS knows it.",
                            &["10.40.1.21"],
                        ),
                        entry(
                            2,
                            LogKind::Routed,
                            "acme",
                            "Sent jira.acme.internal through ACME.",
                            "Only ACME\u{2019}s DNS knows it.",
                            &["10.40.1.22"],
                        ),
                    ]
                })
                .into_iter()
                .flatten(),
        )
        .collect(),
        traffic,
        // As in settings.html.
        settings: [
            ("probe_wait_secs", "3"),
            ("forget_after_days", "7"),
            ("order", "acme\nnord\nhome"),
            ("both", "ask"),
            // practices-allow types: the sample's settings, keyed as craked sends them
            ("never", "**.mybank.example\n192.168.1.0/24"),
            ("ask_unknown", "true"),
            ("keep_private", "true"),
            ("log_days", "30"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect(),
        // ACME's and Nordbank's hosts, as tunnel detail and Traffic list them.
        host_rows: [
            (
                "acme".to_owned(),
                acme_hosts(jiff::Timestamp::now().as_second() as u64),
            ),
            (
                "nord".to_owned(),
                nord_hosts(jiff::Timestamp::now().as_second() as u64),
            ),
        ]
        .into_iter()
        .collect(),
        ..Default::default()
    }
}

/// The demo with Nordbank's session expired (CRAKE_DEMO=expired).
pub fn demo_expired(mut m: Model) -> Model {
    if let Some(nord) = m.tunnels.iter_mut().find(|t| t.name == "nord") {
        nord.state = "trouble".into();
        nord.hosts = 0;
        nord.why = format!(
            "{}: the server ends sessions after a while (this one after 54 minutes). {}",
            crake_proto::trouble::EXPIRED,
            crake_proto::trouble::SIGN_IN_AGAIN
        );
    }
    m
}

/// The demo with two names too long for one line in "What Crake did"
/// (CRAKE_DEMO=long): Azure's private-link names, as a cluster's are.
pub fn demo_long_names(mut m: Model) -> Model {
    let Some(mut newest) = m.log.last().cloned() else {
        return m;
    };
    for (name, address) in [
        // literal: the demo's sample (made-up private-link names and addresses)
        (
            "aks-acme-nonprod.nonprod.privatelink.westeurope.azmk8s.io",
            "10.40.97.4",
        ),
        // literal: the demo's sample
        (
            "aks-acme-prod.prod.privatelink.westeurope.azmk8s.io",
            "10.40.161.4",
        ),
    ] {
        newest.kind = LogKind::Routed;
        newest.tunnel = Some("acme".into());
        newest.message = format!("Sent {name} through ACME.");
        newest.reason = Some(format!(
            "Public DNS didn\u{2019}t know it; ACME\u{2019}s DNS knows it as {address}. Routed before the first packet."
        ));
        newest.hosts = vec![address.into()];
        m.log.push(newest.clone());
    }
    m
}

/// The demo with a process OpenVPN 3 left running (CRAKE_DEMO=leftover;
/// design/proposals/leftover-warning.html).
pub fn demo_leftover(mut m: Model) -> Model {
    m.leftovers.push(Leftover {
        // literal: the demo's sample (a process number, as the user saw one)
        pid: 2_415_678,
        started: 1,
        session: "Globex".into(),
    });
    m
}

/// Globex, an OpenVPN 3 tunnel whose profile OpenVPN 3 keeps locked, stays
/// on it (CRAKE_DEMO=staying; design/proposals/openvpn-tunnel.html, 5).
pub fn demo_staying(mut m: Model) -> Model {
    m.staying.push(super::Staying {
        tunnel: "globex".into(),
        title: crate::openvpn::LOCKED_TITLE.replace("{}", "Globex"),
        why: crate::openvpn::LOCKED_WHY.replace("{}", "Globex"),
    });
    m
}

/// The demo with Nordbank an OpenVPN 3 tunnel whose profile's name is too
/// long for its fact (CRAKE_DEMO=openvpn3): tunnel detail's "Edit…" and a
/// name cut with "…" (design/proposals/edit-ovpn-profile.html).
pub fn demo_openvpn3(mut m: Model) -> Model {
    if let Some(nord) = m.tunnels.iter_mut().find(|t| t.name == "nord") {
        nord.protocol = "openvpn3".into();
        nord.gateway = "nordbank-production-eu-west-2-split".into();
        // literal: the demo's sample (up for 1 h 12 min, on the address its server gave it)
        nord.address = "10.8.0.6".into();
        // literal: the demo's sample (up for 1 h 12 min)
        nord.since = jiff::Timestamp::now().as_second().max(0).unsigned_abs() - 72 * 60;
    }
    m
}

// literal: the design's sample data (design/screens), for CRAKE_DEMO
/// Tunnel detail's sample (design/screens/tunnel-detail.html), for
/// `CRAKE_DEMO=1 CRAKE_SHOW=detail:acme`: ACME connected for 4 h 53 min,
/// its five learned hosts (wiki pinned), its DNS and pushed network, and
/// traffic since the morning, all relative to now.
// literal: the design's sample data (design/screens/tunnel-detail.html)
/// ACME's hosts in the sample: (target, name, minutes since learned, how,
/// minutes since used, pinned).
const ACME_HOSTS: [(&str, &str, u64, &str, u64, bool); 5] = [
    ("10.40.3.21", "git.acme.internal", 3, "probe", 0, false),
    ("10.62.0.18", "", 157, "probe", 12, false),
    ("10.40.8.4", "wiki.acme.internal", 250, "dns", 60, true),
    ("10.40.8.9", "jira.acme.internal", 252, "dns", 3, false),
    (
        "10.40.9.30",
        "builds.acme.example",
        284,
        "split",
        120,
        false,
    ),
];

// literal: the demo's sample data, as the panel's decisions say
/// Nordbank's hosts in the sample, as `ACME_HOSTS`: the two the panel and
/// Traffic show, both learned.
const NORD_HOSTS: [(&str, &str, u64, &str, u64, bool); 2] = [
    (
        "172.22.4.9",
        "sftp.nordbank.example",
        137,
        "probe",
        0,
        false,
    ),
    (
        "172.22.4.30",
        "portal.nordbank.example",
        190,
        "dns",
        2,
        false,
    ),
];

/// ACME's host rows as craked would list them, `now` seconds since the
/// epoch, and the short name chosen for it (expert, 22 minutes ago).
fn acme_hosts(now: u64) -> Vec<HostRow> {
    // What was added by hand, the newest first.
    // practices-allow types: the sample's target, as craked writes it
    let added = |target: &str, addresses: usize, used_ago: u64| HostRow {
        target: target.into(),
        kind: RowKind::Added,
        addresses: Some(addresses),
        learned: Some((now, "you".into())),
        used_ago: Some(used_ago),
        ..HostRow::default()
    };
    // literal: the design's sample
    let twelve = std::time::Duration::from_mins(12);
    // literal: the design's sample
    let mut rows = vec![added("**.build.acme.internal", 4, twelve.as_secs())];
    // literal: the design's sample
    rows.push(added("test-api.acme.internal", 3, 0));
    rows.extend(self::rows(&ACME_HOSTS, now));
    rows.push(HostRow {
        target: "expert".into(),
        name: Some("expert.corp.acme.internal".into()),
        kind: RowKind::Short,
        // literal: the design's sample (chosen 22 minutes ago)
        learned: Some((now - 22 * crate::units::SECS_PER_MINUTE, "you".into())),
        ..HostRow::default()
    });
    // literal: the design's sample (names-of-a-learned-host.html)
    let git = rows.iter_mut().find(|r| r.kind == RowKind::Learned);
    git.expect("the first of ACME_HOSTS").also = ["code.acme.internal", "registry.acme.internal"]
        .map(str::to_owned)
        .into();
    rows
}

/// Nordbank's host rows, as `acme_hosts`.
fn nord_hosts(now: u64) -> Vec<HostRow> {
    rows(&NORD_HOSTS, now)
}

// literal: minutes to seconds
fn rows(hosts: &[(&str, &str, u64, &str, u64, bool)], now: u64) -> Vec<HostRow> {
    hosts
        .iter()
        .map(|(target, name, learned, how, used, pinned)| HostRow {
            target: (*target).into(),
            name: (!name.is_empty()).then(|| (*name).into()),
            kind: if *pinned {
                RowKind::Pinned
            } else {
                RowKind::Learned
            },
            learned: Some((now - learned * 60, (*how).into())),
            used_ago: (!pinned).then_some(used * 60),
            ..HostRow::default()
        })
        .collect()
}

// literal: the design's sample data (design/screens/tunnel-detail.html)
pub fn demo_detail() -> Model {
    let mut m = demo();
    let now = jiff::Timestamp::now().as_second() as u64;
    if let Some(acme) = m.tunnels.iter_mut().find(|t| t.name == "acme") {
        acme.address = "10.40.12.7".into();
        acme.since = now - (4 * 60 + 53) * 60;
        acme.transport = "DTLS".into();
        acme.dns = vec!["10.40.0.53".into()];
        acme.split_include = vec!["10.40.0.0/16".into()];
        acme.hosts = 6;
    }
    m.host_rows.insert("acme".into(), acme_hosts(now));
    let hosts = ACME_HOSTS;
    // Busy since about 4 h 54 min ago, as the design's 8:30 to 13:24.
    let minute = now / 60;
    let mut walk = Walk(9);
    let traffic = (0..=294u64)
        .map(|i| {
            let seed = walk.next();
            (minute - 294 + i, 50_000 + seed * 40)
        })
        .collect();
    m.tunnel_traffic.insert("acme".into(), traffic);
    for (target, name, learned, how, ..) in hosts {
        let ts = jiff::Timestamp::from_second((now - learned * 60) as i64)
            .unwrap_or_else(|_| jiff::Timestamp::now())
            .to_string();
        let shown = if name.is_empty() { target } else { name };
        m.log.push(LogEntry {
            ts,
            kind: LogKind::Routed,
            tunnel: Some("acme".into()),
            message: format!("Sent {shown} through ACME."),
            reason: Some(how.into()),
            hosts: vec![target.into()],
            others: Vec::new(),
            short: None,
            race: None,
            outage: None,
        });
    }
    m.log.sort_by(|a, b| a.ts.cmp(&b.ts));
    m
}

// literal: the design's sample data (design/screens), for CRAKE_DEMO
/// The log design's sample (design/screens/log.html), for `CRAKE_DEMO=log`:
/// the same rows at the same times today and yesterday, and a day of
/// traffic that gets busy at 8:18, as in its chart.
pub fn demo_log() -> Model {
    log_until(jiff::Timestamp::now())
}

// literal: the design's sample data (design/screens), for CRAKE_DEMO
/// The whole of today's sample, later entries too: what tests use, so they
/// don't depend on the time of day.
#[cfg(test)]
pub fn demo_log_whole_day() -> Model {
    log_until(jiff::Timestamp::MAX)
}

// literal: the design's sample data (design/screens), for CRAKE_DEMO
/// The sample as it stands at `until`: entries after it haven't happened.
fn log_until(until: jiff::Timestamp) -> Model {
    use LogKind::*;
    let mut m = demo();
    let today = jiff::ZonedDateTime::now();
    let at = |days_ago: i64, hm: &str| {
        let time: jiff::civil::Time = hm.parse().unwrap();
        today
            .checked_sub(jiff::SignedDuration::from_hours(24 * days_ago))
            .ok()
            .and_then(|z| z.with().time(time).build().ok())
            .map(|z| z.timestamp().to_string())
            .unwrap_or_default()
    };
    let row =
        |d: i64, hm: &str, kind: LogKind, tunnel: Option<&str>, msg: &str, why: &str| LogEntry {
            ts: at(d, hm),
            kind,
            tunnel: tunnel.map(str::to_owned),
            message: msg.into(),
            reason: Some(why.into()),
            hosts: vec!["10.0.0.1".into()],
            others: Vec::new(),
            short: None,
            race: None,
            outage: None,
        };
    let mut log = vec![
        row(
            1,
            "14:03",
            Routed,
            Some("nord"),
            "Sent 172.22.8.4 through Nordbank.",
            "No answer directly. Nordbank answered in 66\u{a0}ms.",
        ),
        row(
            1,
            "16:20",
            LeftAlone,
            Some("nord"),
            "Left status.nordbank.example alone.",
            "No answer anywhere. It was down for 4 minutes.",
        ),
        row(
            1,
            "17:55",
            System,
            None,
            "Nordbank disconnected.",
            "You switched it off.",
        ),
        row(
            0,
            "08:31",
            System,
            None,
            "ACME and Nordbank connected.",
            "Started with your session.",
        ),
        row(
            0,
            "08:40",
            Routed,
            Some("acme"),
            "Sent builds.acme.example through ACME.",
            "Public name, private address. ACME answered in 47\u{a0}ms.",
        ),
        row(
            0,
            "09:12",
            Routed,
            Some("acme"),
            "Sent jira.acme.internal through ACME.",
            "Only ACME\u{2019}s DNS knows the name. Routed before the first packet.",
        ),
        row(
            0,
            "09:14",
            Routed,
            Some("acme"),
            "Sent wiki.acme.internal through ACME.",
            "Only ACME\u{2019}s DNS knows the name. Routed before the first packet.",
        ),
        row(
            0,
            "10:12",
            Undone,
            Some("acme"),
            "You sent cdn.acme.example direct again.",
            "It was public after all. Crake won\u{2019}t relearn it on its own.",
        ),
        row(
            0,
            "10:47",
            Routed,
            Some("acme"),
            "Sent 10.62.0.18 through ACME.",
            "No answer directly. ACME answered in 52\u{a0}ms.",
        ),
        LogEntry {
            race: Some(Race {
                direct: Direct::Refused,
                through: Duration::from_millis(61),
            }),
            ..row(
                0,
                "11:04",
                Routed,
                Some("nord"),
                "Sent sftp.nordbank.example through Nordbank.",
                "Refused directly. Nordbank answered in 61\u{a0}ms.",
            )
        },
        row(
            0,
            "11:30",
            Routed,
            Some("nord"),
            "Sent 172.22.8.4 through Nordbank.",
            "No answer directly. Nordbank answered in 70\u{a0}ms.",
        ),
        LogEntry {
            outage: Some(Outage::Lost),
            ..row(
                0,
                "12:40:20",
                System,
                Some("acme"),
                "ACME lost the gateway. Trying again.",
                "Its 5 hosts can\u{2019}t be reached until it\u{2019}s back. Everything else goes direct as usual.",
            )
        },
        LogEntry {
            outage: Some(Outage::Back {
                gone: Duration::from_secs(42),
            }),
            ..row(
                0,
                "12:41:02",
                System,
                Some("acme"),
                "ACME is back.",
                "Gone for 42\u{a0}s. Its 5 hosts go through it again.",
            )
        },
        row(
            0,
            "13:02",
            LeftAlone,
            Some("acme"),
            "Left 10.62.0.77 alone.",
            "No answer just then, directly or through ACME. Nothing was changed.",
        ),
        LogEntry {
            race: Some(Race {
                direct: Direct::NoAnswer {
                    waited: Duration::from_secs(3),
                },
                through: Duration::from_millis(38),
            }),
            ..row(
                0,
                "13:21",
                Routed,
                Some("acme"),
                "Sent git.acme.internal through ACME.",
                "No answer directly. ACME answered in 38\u{a0}ms.",
            )
        },
    ];
    log.retain(|e| e.ts.parse::<jiff::Timestamp>().is_ok_and(|t| t <= until));
    m.log = log;
    let midnight = today
        .start_of_day()
        .map(|z| z.timestamp().as_second() as u64 / 60)
        .unwrap_or(0);
    let now = jiff::Timestamp::now().as_second() as u64 / 60;
    let mut walk = Walk(3);
    m.days = (0..)
        .map(|i| midnight + i)
        .take_while(|slot| *slot <= now)
        .map(|slot| {
            let seed = walk.next();
            let hour = (slot - midnight) as f32 / 60.;
            let busy = hour > 8.3;
            let bytes = if busy {
                2_000_000 + seed * 120
            } else if seed % 10 < 3 {
                300_000 + seed * 4
            } else {
                0
            };
            (slot, bytes)
        })
        .collect();
    m
}

/// A small random walk for the demo's charts, the same every run: a linear
/// congruential generator with Numerical Recipes' short constants.
struct Walk(u64);

impl Walk {
    const MULTIPLIER: u64 = 9301;
    const INCREMENT: u64 = 49297;
    const MODULUS: u64 = 233_280;

    fn next(&mut self) -> u64 {
        self.0 = (self.0 * Self::MULTIPLIER + Self::INCREMENT) % Self::MODULUS;
        self.0
    }
}
