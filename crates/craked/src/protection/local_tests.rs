//! A company's range that is also the network at home: the router and its
//! DNS do what a connection needs, and nothing else.

use super::disk::{Disk, Read};
use super::ledger::{Conflict, Network, NetworkId, Proposal, Question, Sight, Source, Unclear};
use super::span::Span;
use super::world::{Assurance, Stopped, Way, World};
use super::*;

const ROUTER: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1));
const DNS: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 2));
const PRINTER: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 9));

fn home(number: u64, sight: Sight) -> Network {
    Network {
        id: NetworkId(number),
        subnet: Span::of(target("192.168.1.0/24")).unwrap(),
        router: Some(ROUTER),
        resolvers: vec![DNS],
        sight,
    }
}

/// ACME, off, with `targets`, on the network at home.
fn at_home(targets: &[Target], sight: Sight) -> World {
    let mut world = World::start(Disk::default());
    world.change(|a| a.register(ACME, TERMS)).unwrap();
    world
        .change(|a| a.protect(Request(1), ACME, targets))
        .unwrap();
    world.change(|a| a.joined(home(1, sight))).unwrap();
    world
}

#[test]
fn the_router_and_dns_do_only_what_a_connection_needs() {
    let world = at_home(&["192.168.0.0/16"].map(target), Sight::Names);
    assert!(world.lets(ROUTER, Way::Gateway));
    assert!(world.lets(DNS, Way::Lookup));
    for addr in [ROUTER, DNS, PRINTER] {
        assert!(!world.lets(addr, Way::Direct), "{addr}: no general access");
        assert!(!world.authority.may_go_direct(addr), "{addr}");
    }
    assert!(!world.lets(DNS, Way::Gateway) && !world.lets(ROUTER, Way::Lookup));
    assert!(!world.lets(PRINTER, Way::Gateway) && !world.lets(PRINTER, Way::Lookup));
    assert!(world.authority.conflicts().is_empty());
    assert_eq!(world.assurance(), Assurance::Confirmed);
}

#[test]
fn a_companys_names_are_never_asked_of_the_local_dns() {
    let a = at_home(&["192.168.0.0/16"].map(target), Sight::Names).authority;
    assert!(a.may_ask(DNS, Question::Public));
    assert!(!a.may_ask(DNS, Question::Company));
    assert!(!a.may_ask(DNS, Question::Unknown), "not sure isn't public");
    assert!(!a.may_ask(PRINTER, Question::Public));
    assert!(a.may_ask(ELSEWHERE, Question::Public));
    assert!(!a.may_ask(ELSEWHERE, Question::Company));
}

#[test]
fn an_address_protected_by_itself_stays_blocked() {
    let both = ["192.168.0.0/16", "192.168.1.1", "192.168.1.2"];
    let world = at_home(&both.map(target), Sight::Names);
    assert!(!world.lets(ROUTER, Way::Gateway) && !world.lets(DNS, Way::Lookup));
    assert!(!world.authority.may_ask(DNS, Question::Public));
    let why = Unclear::ProtectedByItself;
    let said = [ROUTER, DNS].map(|addr| Conflict { addr, why });
    assert_eq!(world.authority.conflicts(), said);
}

/// The filter sees ports and not names, unless every lookup goes through
/// Crake; without either it can't tell a lookup from anything else.
#[test]
fn what_cannot_be_told_apart_stays_blocked_and_is_explained() {
    let why = Unclear::CannotTell;
    let ports = at_home(&["192.168.0.0/16"].map(target), Sight::Ports);
    assert!(ports.lets(ROUTER, Way::Gateway) && !ports.lets(DNS, Way::Lookup));
    assert_eq!(ports.authority.conflicts(), [Conflict { addr: DNS, why }]);
    let nothing = at_home(&["192.168.0.0/16"].map(target), Sight::Nothing);
    assert!(!nothing.lets(ROUTER, Way::Gateway));
    assert_eq!(nothing.authority.conflicts().len(), 2);
}

/// A network may name any address as its DNS, a company's too.
#[test]
fn an_address_outside_the_local_network_is_not_local() {
    let mut world = at_home(&["10.0.0.0/8"].map(target), Sight::Names);
    assert!(world.lets(DNS, Way::Direct), "nobody's");
    let far = ip("10.1.2.3");
    let claims = Network {
        resolvers: vec![far],
        ..home(2, Sight::Names)
    };
    world.change(|a| a.joined(claims)).unwrap();
    assert!(!world.lets(far, Way::Lookup));
    let why = Unclear::NotLocal;
    assert_eq!(world.authority.conflicts(), [Conflict { addr: far, why }]);
}

#[test]
fn another_network_takes_the_earlier_ones_place() {
    let mut world = at_home(&["192.168.0.0/16"].map(target), Sight::Names);
    let router = ip("192.168.7.1");
    let cafe = Network {
        id: NetworkId(2),
        subnet: Span::of(target("192.168.7.0/24")).unwrap(),
        router: Some(router),
        resolvers: vec![router],
        sight: Sight::Names,
    };
    world.change(|a| a.joined(cafe)).unwrap();
    assert!(world.lets(router, Way::Gateway) && world.lets(router, Way::Lookup));
    assert!(!world.lets(ROUTER, Way::Gateway) && !world.lets(DNS, Way::Lookup));
    let late = world.authority.joined(home(1, Sight::Names));
    assert_eq!(late, Err(Refused::Stale), "a late word about home");
    assert_eq!(world.authority.left(NetworkId(1)), Err(Refused::Stale));
    world.change(|a| a.left(NetworkId(2))).unwrap();
    assert!(!world.lets(router, Way::Gateway));
}

#[test]
fn a_start_begins_without_a_network() {
    let mut world = at_home(&["192.168.0.0/16"].map(target), Sight::Names);
    let rebooted = World::start(world.disk.clone());
    world.restart();
    for world in [world, rebooted] {
        assert!(!world.lets(ROUTER, Way::Gateway) && !world.lets(DNS, Way::Lookup));
    }
}

/// Whether the router is protected by itself can't be known then.
#[test]
fn lost_records_allow_nothing_local() {
    let mut world = at_home(&["192.168.0.0/16"].map(target), Sight::Names);
    world.disk.guard = Read::Damaged;
    world.disk.ledger = Read::Damaged;
    world.restart_with(&[]);
    assert!(!world.lets(ROUTER, Way::Gateway) && !world.lets(DNS, Way::Lookup));
    assert!(!world.authority.may_ask(DNS, Question::Public));
    assert!(!world.authority.may_ask(ELSEWHERE, Question::Company));
    assert!(world.change(|a| a.joined(home(2, Sight::Names))).is_err());
}

/// The system's messages can come late, or twice.
#[test]
fn a_late_word_about_a_network_changes_nothing() {
    let mut world = at_home(&["192.168.0.0/16"].map(target), Sight::Names);
    let stale = Err(Stopped::Refused(Refused::Stale));
    assert_eq!(world.change(|a| a.joined(home(1, Sight::Names))), stale);
    world.change(|a| a.joined(home(2, Sight::Names))).unwrap();
    assert_eq!(world.change(|a| a.left(NetworkId(1))), stale);
    assert!(world.lets(ROUTER, Way::Gateway));
}

/// The filter doesn't block it yet, and Crake sends nothing there by itself:
/// public lookups go on, or it says why they don't.
#[test]
fn dns_in_a_range_under_review_is_used_or_explained() {
    let dns = ip("198.51.100.53");
    let on = |sight| {
        let mut world = World::start(Disk::default());
        world.change(|a| a.register(ACME, TERMS)).unwrap();
        let policy = Proposal {
            owner: ACME,
            terms: TERMS,
            source: Source::Policy,
            targets: ["0.0.0.0/1", "198.51.100.0/24"].map(target).to_vec(),
        };
        world.change(|a| a.propose(Request(1), &policy)).unwrap();
        let network = Network {
            subnet: Span::of(target("198.51.100.0/24")).unwrap(),
            router: Some(ip("198.51.100.1")),
            resolvers: vec![dns],
            ..home(1, sight)
        };
        world.change(|a| a.joined(network)).unwrap();
        world.authority
    };
    let names = on(Sight::Names);
    assert_eq!(names.verdict(dns), Verdict::UnderReview);
    assert!(names.may_ask(dns, Question::Public));
    assert!(!names.may_ask(dns, Question::Company));
    let ports = on(Sight::Ports);
    assert!(!ports.may_ask(dns, Question::Public));
    let why = Unclear::CannotTell;
    assert_eq!(ports.conflicts(), [Conflict { addr: dns, why }]);
}
