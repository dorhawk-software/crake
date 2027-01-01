//! What a check says, in a world of the test's own. Nothing is asked or
//! tried that the test didn't name: that alone fails it.

use super::world::{Device, Timed};
use super::*;
use crate::config::Protocol;
use crate::own::{Mode, OwnTunnel};

const TOOK: Duration = Duration::from_millis(31);
const INSIDE: IpAddr = IpAddr::V4(Ipv4Addr::new(10, 40, 3, 21));
const PUBLIC: IpAddr = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 80));

/// What one DNS says about every name asked.
#[derive(Clone)]
struct Dns {
    /// A tunnel's device; none: the network's.
    device: Option<Device>,
    says: Said,
}

/// What a host does, tried one way.
#[derive(Clone)]
struct Meets {
    path: Path,
    address: IpAddr,
    does: Reached,
}

#[derive(Clone, Default)]
struct Told {
    dns: Vec<Dns>,
    hosts: Vec<Meets>,
}

impl World for Told {
    // practices-allow simple: the world's own signature
    async fn ask(&self, servers: &Servers, name: &Name, _: Duration) -> Timed<Said> {
        let asked = self.dns.iter().find(|d| d.device == servers.device);
        let dns = asked.unwrap_or_else(|| panic!("{:?} was asked about {name}", servers.device));
        Timed {
            value: dns.says.clone(),
            took: TOOK,
        }
    }

    async fn reach(&self, to: SocketAddr, path: Path, _: Duration) -> Timed<Reached> {
        let mut hosts = self.hosts.iter();
        let met = hosts.find(|h| h.path == path && h.address == to.ip());
        let met = met.unwrap_or_else(|| panic!("{to} was tried {path:?}"));
        Timed {
            value: met.does,
            took: TOOK,
        }
    }
}

/// ACME (its names: acme.internal; its gateway's: acme.example) and
/// Nordbank (nordbank.internal), up unless a test says otherwise.
struct Bench {
    _dir: tempfile::TempDir,
    m: Arc<Manager>,
    told: Told,
}

/// Which tunnel: its place in the config.
#[derive(Clone, Copy, PartialEq, Eq)]
enum T {
    Acme,
    Nordbank,
}

impl T {
    const ALL: [Self; 2] = [Self::Acme, Self::Nordbank];

    fn name(self) -> &'static str {
        match self {
            Self::Acme => "acme",
            Self::Nordbank => "nordbank",
        }
    }

    fn device(self) -> Device {
        Device(format!("crake-{}", self.name()))
    }

    fn path(self) -> Path {
        Path::Marked(crate::routing::ids(self as usize).mark)
    }

    fn label(self) -> Tunnel {
        Tunnel(self.name().to_owned())
    }

    fn way(self) -> Way {
        Way::Through(self.label())
    }
}

impl Bench {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let tunnels = T::ALL.map(|t| {
            let gateway = format!("vpn.{}.example", t.name());
            let mut tunnel = TunnelConfig::new(t.name(), &gateway, Protocol::Anyconnect);
            tunnel.dns_domains = vec![format!("{}.internal", t.name())];
            tunnel
        });
        let m = Manager::new(Config {
            log_path: dir.path().join("log"),
            state_path: dir.path().join("hosts.json"),
            managed_dir: dir.path().join("managed.d"),
            use_resolved: false,
            apply_network: false,
            tunnels: tunnels.to_vec(),
            ..Default::default()
        })
        .unwrap();
        let bench = Self {
            _dir: dir,
            m,
            told: Told::default(),
        };
        for t in T::ALL {
            bench.up(t);
        }
        bench
    }

    fn up(&self, t: T) {
        let mut map = self.m.tunnels.lock().unwrap();
        let entry = map.get_mut(t.name()).unwrap();
        entry.state = TunnelState::Connected;
        entry.routed = true;
        entry.info = Some(TunnelInfo {
            device: t.device().0,
            dns: vec![Ipv4Addr::new(10, 40, 0, 53)],
            ..TunnelInfo::default()
        });
    }

    fn off(&self, t: T, state: TunnelState) {
        let mut map = self.m.tunnels.lock().unwrap();
        let entry = map.get_mut(t.name()).unwrap();
        entry.state = state;
        entry.routed = false;
        entry.info = None;
    }

    /// `t`'s own settings, as the app saves them.
    fn set(&self, t: T, mode: Mode, except: &[Name]) {
        let mut own: OwnTunnel = serde_json::from_str(
            r#"{"name": "", "display_name": "", "gateway": "", "protocol": "anyconnect",
                "list": ["**.acme.internal"]}"#,
        )
        .unwrap();
        own.mode = mode;
        own.except = except.iter().map(ToString::to_string).collect();
        let mut map = self.m.tunnels.lock().unwrap();
        map.get_mut(t.name()).unwrap().config.own = Some(own);
    }

    fn network_says(mut self, says: Said) -> Self {
        self.told.dns.push(Dns { device: None, says });
        self
    }

    fn dns_says(mut self, t: T, says: Said) -> Self {
        let device = Some(t.device());
        self.told.dns.push(Dns { device, says });
        self
    }

    fn meets(mut self, path: Path, address: IpAddr, does: Reached) -> Self {
        self.told.hosts.push(Meets {
            path,
            address,
            does,
        });
        self
    }

    async fn check(&self, text: &str) -> Check {
        let typed = Typed::read(text, |short| self.m.whole_name(short)).unwrap();
        let before = self.left_behind();
        let check = self.m.check_in(self.told.clone(), typed).await;
        assert_eq!(self.left_behind(), before, "a check changes nothing");
        check
    }

    /// Everything a check could have left behind.
    fn left_behind(&self) -> String {
        format!(
            "{:?} {:?} {:?} {:?}",
            self.m.hosts.lock().unwrap().tunnels,
            self.m.seen_names.lock().unwrap(),
            self.m.probed.lock().unwrap(),
            self.m.log.recent(100),
        )
    }

    fn learn(&self, t: T, address: IpAddr) {
        let mut store = self.m.hosts.lock().unwrap();
        let hosts: &mut TunnelHosts = store.tunnel(t.name());
        hosts.learn(address, "dns", Duration::from_secs(600));
    }
}

fn ip(text: &str) -> IpAddr {
    text.parse().unwrap()
}

fn at(address: IpAddr) -> Said {
    Said::Addresses(vec![address])
}

fn acme_internal() -> Domain {
    Domain("acme.internal".into())
}

/// Who was asked, in order.
fn asked(questions: &[Question]) -> Vec<Way> {
    questions.iter().map(|q| q.whose.clone()).collect()
}

#[tokio::test]
async fn a_tunnels_name_is_asked_of_that_tunnel_alone() {
    let bench =
        Bench::new()
            .dns_says(T::Acme, at(INSIDE))
            .meets(T::Acme.path(), INSIDE, Reached::Answers);
    let would = bench.check("git.acme.internal").await;
    assert_eq!(would.found, Found::Goes(T::Acme.way(), When::Opened));
    assert_eq!(
        would.because,
        Because::Domain(acme_internal(), T::Acme.label())
    );
    assert_eq!(asked(&would.asked), [T::Acme.way()]);
    assert_eq!(would.asked[0].servers, [ip("10.40.0.53")]);
    assert_eq!(would.asked[0].took, TOOK);
    assert_eq!((would.port, would.aside), (443, false));
    // Routed already: it goes, not would go.
    bench.learn(T::Acme, INSIDE);
    let goes = bench.check("git.acme.internal").await;
    assert_eq!(goes.found, Found::Goes(T::Acme.way(), When::Now));
}

#[tokio::test]
async fn a_tunnels_silent_dns_is_named() {
    let bench = Bench::new().dns_says(T::Nordbank, Said::Silent);
    let check = bench.check("portal.nordbank.internal").await;
    assert_eq!(check.found, Found::DnsSilent(T::Nordbank.way()));
    assert!(check.tried.is_empty());
    let bench = Bench::new().dns_says(T::Nordbank, Said::Refused);
    let check = bench.check("portal.nordbank.internal").await;
    assert_eq!(check.found, Found::DnsRefused(T::Nordbank.way()));
    let bench = Bench::new().dns_says(T::Nordbank, Said::NoAddress);
    let check = bench.check("portal.nordbank.internal").await;
    assert_eq!(check.found, Found::NoAddress);
}

#[tokio::test]
async fn a_host_that_doesnt_answer_says_which_way_it_was_tried() {
    let bench =
        Bench::new()
            .dns_says(T::Acme, at(INSIDE))
            .meets(T::Acme.path(), INSIDE, Reached::Silent);
    let check = bench.check("git.acme.internal:8443").await;
    assert_eq!(check.found, Found::Quiet(T::Acme.way()));
    assert_eq!((check.port, check.tried.len()), (8443, 1));
}

/// Kept private while its tunnel is off: nobody is asked.
#[tokio::test]
async fn a_name_of_a_tunnel_thats_off_is_asked_of_nobody() {
    let bench = Bench::new();
    bench.off(T::Acme, TunnelState::Off);
    let check = bench.check("git.acme.internal").await;
    let off = Found::Unasked(Unasked::Off(acme_internal(), T::Acme.label()));
    assert_eq!(check.found, off);
    bench.off(T::Acme, TunnelState::Connecting);
    let check = bench.check("git.acme.internal").await;
    let connecting = Found::Unasked(Unasked::Connecting(acme_internal(), T::Acme.label()));
    assert_eq!(check.found, connecting);
    // Not kept private: public DNS is asked, as an app's question is.
    bench.m.settings.lock().unwrap().keep_private = false;
    let bench = bench
        .network_says(Said::NoSuchName)
        .dns_says(T::Nordbank, Said::NoSuchName);
    let check = bench.check("git.acme.internal").await;
    assert_eq!(check.found, Found::NoSuchName);
}

#[tokio::test]
async fn a_public_name_goes_directly() {
    let bench = Bench::new()
        .network_says(at(PUBLIC))
        .meets(Path::AsApps, PUBLIC, Reached::Answers);
    let check = bench.check("news.example").await;
    assert_eq!(check.found, Found::Goes(Way::Direct, When::Now));
    assert_eq!(check.because, Because::Anyone);
}

/// Only a tunnel knows it: asked in turn, and it would go through the one
/// that does.
#[tokio::test]
async fn a_name_only_a_tunnel_knows_is_found_there() {
    let bench = Bench::new()
        .network_says(Said::NoSuchName)
        .dns_says(T::Acme, Said::NoSuchName)
        .dns_says(T::Nordbank, at(INSIDE))
        .meets(T::Nordbank.path(), INSIDE, Reached::Answers);
    let check = bench.check("db.partner.example").await;
    assert_eq!(check.found, Found::Goes(T::Nordbank.way(), When::Opened));
    let all = [Way::Direct, T::Acme.way(), T::Nordbank.way()];
    assert_eq!(asked(&check.asked), all);
    // "Ask me first": not before you say so.
    bench.set(T::Nordbank, Mode::Ask, &[]);
    let check = bench.check("db.partner.example").await;
    assert_eq!(check.found, Found::Goes(T::Nordbank.way(), When::Asked));
}

#[tokio::test]
async fn a_name_nobody_knows() {
    let bench = Bench::new()
        .network_says(Said::NoSuchName)
        .dns_says(T::Acme, Said::NoSuchName)
        .dns_says(T::Nordbank, Said::NoSuchName);
    assert_eq!(bench.check("nope.example").await.found, Found::NoSuchName);
    // A DNS that didn't answer may know it.
    let bench = Bench::new()
        .network_says(Said::NoSuchName)
        .dns_says(T::Acme, Said::Silent)
        .dns_says(T::Nordbank, Said::NoSuchName);
    let check = bench.check("nope.example").await;
    assert_eq!(check.found, Found::DnsSilent(T::Acme.way()));
}

/// "Find unknown names through your tunnels" off: that's said, unless
/// there's no tunnel to ask.
#[tokio::test]
async fn the_setting_that_keeps_tunnels_from_being_asked_is_named() {
    let bench = Bench::new().network_says(Said::NoSuchName);
    bench.m.settings.lock().unwrap().ask_unknown = false;
    let check = bench.check("db.partner.example").await;
    assert_eq!(check.found, Found::Unasked(Unasked::Setting));
    for t in T::ALL {
        bench.off(t, TunnelState::Off);
    }
    let check = bench.check("db.partner.example").await;
    assert_eq!(check.found, Found::NoSuchName);
}

/// Stepped aside, Crake asks no tunnel about a name that's nobody's.
#[tokio::test]
async fn stepped_aside_the_tunnels_arent_asked() {
    let bench = Bench::new().network_says(Said::NoSuchName);
    let name = Name::new("expenses.partner.example").unwrap();
    let mut look = Look {
        mgr: &bench.m,
        world: bench.told.clone(),
        port: 443,
        asked: Vec::new(),
        tried: Vec::new(),
    };
    let found = look.name(&name, &Route::Anyone, true).await;
    assert_eq!(found, Found::Unasked(Unasked::Aside));
}

#[tokio::test]
async fn the_never_list_keeps_it_direct() {
    let bench = Bench::new()
        .network_says(at(INSIDE))
        .meets(Path::AsApps, INSIDE, Reached::Refused);
    bench.m.settings.lock().unwrap().never = vec!["**.partner.example".into()];
    let check = bench.check("db.partner.example").await;
    assert_eq!(check.because, Because::Never);
    assert_eq!(check.found, Found::Quiet(Way::Direct));
}

/// Linux asks the tunnel's DNS about it all the same, and it goes direct.
#[tokio::test]
async fn a_name_left_out_of_a_tunnel_goes_directly() {
    let bench = Bench::new()
        .network_says(at(PUBLIC))
        .dns_says(T::Acme, at(PUBLIC))
        .meets(Path::AsApps, PUBLIC, Reached::Answers);
    let out = Name::new("status.acme.internal").unwrap();
    bench.set(T::Acme, Mode::List, &[out]);
    let check = bench.check("status.acme.internal").await;
    assert_eq!(check.found, Found::Goes(Way::Direct, When::Now));
    if cfg!(not(target_os = "linux")) {
        assert_eq!(check.because, Because::LeftOut(T::Acme.label()));
        assert_eq!(asked(&check.asked), [Way::Direct]);
    }
}

#[tokio::test]
async fn a_name_you_added_goes_through_whatever_it_is() {
    let bench = Bench::new()
        .network_says(at(PUBLIC))
        .dns_says(T::Acme, Said::NoSuchName)
        .meets(T::Acme.path(), PUBLIC, Reached::Answers);
    let what = "dev.partner.example".parse().unwrap();
    bench.m.add(T::Acme.name(), &what).await.unwrap();
    let check = bench.check("dev.partner.example").await;
    assert_eq!(check.because, Because::Added(T::Acme.label()));
    assert_eq!(check.found, Found::Goes(T::Acme.way(), When::Opened));
}

/// The company's own public name has another address inside.
#[tokio::test]
async fn a_public_name_with_an_address_inside_goes_through() {
    let public = || {
        Bench::new()
            .network_says(at(PUBLIC))
            .dns_says(T::Acme, at(INSIDE))
    };
    let bench = public().meets(T::Acme.path(), INSIDE, Reached::Answers);
    let check = bench.check("pay.acme.example").await;
    assert_eq!(check.found, Found::Goes(T::Acme.way(), When::Opened));
    // It doesn't answer inside: the public one stands.
    let bench = public()
        .meets(T::Acme.path(), INSIDE, Reached::Silent)
        .meets(Path::AsApps, PUBLIC, Reached::Answers);
    let check = bench.check("pay.acme.example").await;
    assert_eq!(check.found, Found::Goes(Way::Direct, When::Now));
}

#[tokio::test]
async fn a_full_tunnel_takes_everything() {
    let bench =
        Bench::new()
            .dns_says(T::Acme, at(PUBLIC))
            .meets(T::Acme.path(), PUBLIC, Reached::Answers);
    bench.set(T::Acme, Mode::Full, &[]);
    let check = bench.check("news.example").await;
    assert_eq!(check.because, Because::Everything(T::Acme.label()));
    assert_eq!(check.found, Found::Goes(T::Acme.way(), When::Now));
}

/// An address that doesn't answer directly is tried through each tunnel.
#[tokio::test]
async fn an_address_is_tried_directly_then_through_the_tunnels() {
    let silent = || {
        Bench::new()
            .meets(Path::AsApps, INSIDE, Reached::Silent)
            .meets(T::Acme.path(), INSIDE, Reached::Refused)
    };
    let bench = silent().meets(T::Nordbank.path(), INSIDE, Reached::Answers);
    let check = bench.check(&INSIDE.to_string()).await;
    assert_eq!(check.because, Because::Address);
    assert!(check.asked.is_empty());
    assert_eq!(check.found, Found::Goes(T::Nordbank.way(), When::Opened));
    let bench = silent().meets(T::Nordbank.path(), INSIDE, Reached::Silent);
    let check = bench.check(&INSIDE.to_string()).await;
    assert_eq!(check.found, Found::Quiet(Way::Direct));
    assert_eq!(check.tried.len(), 3);
}

/// What craked sends out for a check is never probed: no tunnel learns it.
#[tokio::test]
async fn a_look_teaches_no_tunnel() {
    let bench = Bench::new();
    let flow = crate::conntrack::Flow {
        src: ip("192.0.2.2"),
        dst: INSIDE,
        sport: 50_123,
        dport: 443,
        udp: false,
    };
    bench.m.looks.leaves_from(crate::looks::Port(flow.sport));
    let before = bench.left_behind();
    let silent = crate::probe::Direct::NoAnswer(TOOK);
    bench.m.probe(flow, silent).await;
    assert!(!bench.m.direct_first(flow).await);
    assert_eq!(bench.left_behind(), before);
}
