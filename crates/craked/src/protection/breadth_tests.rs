//! What a tunnel may ask to protect, one range at a time and all together.

use super::breadth::{NotTaken, Taken, WIDEST};
use super::disk::Kept;
use super::ledger::{Approval, Authority, Proposal, Source};
use super::span::Span;
use super::*;

const GLOBEX: Tunnel = Tunnel(2);
const FULL: Terms = Terms {
    full: true,
    ..TERMS
};

fn registered(terms: Terms) -> Authority {
    let mut a = Authority::default();
    a.register(ACME, terms).unwrap();
    a.register(GLOBEX, TERMS).unwrap();
    a
}

fn proposal(owner: Tunnel, terms: Terms, source: Source, targets: &[Target]) -> Proposal {
    Proposal {
        owner,
        terms,
        source,
        targets: targets.to_vec(),
    }
}

/// ACME's gateway policy names `targets`.
fn policy(a: &mut Authority, number: u64, terms: Terms, targets: &[Target]) -> Result<(), Refused> {
    a.propose(
        Request(number),
        &proposal(ACME, terms, Source::Policy, targets),
    )
}

fn span(s: &str) -> Span {
    Span::of(target(s)).unwrap()
}

/// What ACME's gateway pushes for "everything but the private ranges".
const ALL_BUT_PRIVATE: [&str; 20] = [
    "0.0.0.0/5",
    "8.0.0.0/7",
    "11.0.0.0/8",
    "12.0.0.0/6",
    "16.0.0.0/4",
    "32.0.0.0/3",
    "64.0.0.0/2",
    "128.0.0.0/3",
    "160.0.0.0/5",
    "168.0.0.0/6",
    "172.0.0.0/12",
    "172.32.0.0/11",
    "172.64.0.0/10",
    "172.128.0.0/9",
    "173.0.0.0/8",
    "174.0.0.0/7",
    "176.0.0.0/4",
    "192.0.0.0/9",
    "193.0.0.0/8",
    "194.0.0.0/7",
];

#[test]
fn a_full_tunnel_that_is_off_blocks_its_networks_and_not_the_machine() {
    let mut a = registered(FULL);
    policy(
        &mut a,
        1,
        FULL,
        &["0.0.0.0/0", "::/0", "198.51.100.0/24", "2001:db8:1::/48"].map(target),
    )
    .unwrap();
    a.protect(Request(2), ACME, &[Target::host(HOST)]).unwrap();
    for addr in [HOST, ip("198.51.100.7"), ip("2001:db8:1::7")] {
        assert!(!a.may_go_direct(addr), "{addr}");
    }
    assert_eq!(a.verdict(ELSEWHERE), Verdict::Unprotected);
    assert_eq!(a.verdict(ip("2001:db8:2::1")), Verdict::Unprotected);
    let said: Vec<_> = a.left_out(ACME).iter().map(|l| l.target).collect();
    assert_eq!(said, [target("0.0.0.0/0"), target("::/0")], "never silent");
    a.up(ACME, FULL, Instance(1)).unwrap();
    assert_eq!(
        a.verdict(ip("198.51.100.7")),
        Verdict::Through(Instance(1)),
        "a full tunnel routes what its policy names"
    );
}

/// The same default route, written in halves or as all but the private
/// ranges: no piece of it is taken for a company's network.
#[test]
fn a_default_route_in_pieces_is_not_a_companys_network() {
    let mut a = registered(FULL);
    policy(&mut a, 1, FULL, &["0.0.0.0/1", "128.0.0.0/1"].map(target)).unwrap();
    assert_eq!(a.verdict(ELSEWHERE), Verdict::Unprotected);
    assert!(a.kept().is_empty());
    let mut a = registered(FULL);
    policy(&mut a, 1, FULL, &ALL_BUT_PRIVATE.map(target)).unwrap();
    assert!(a.kept().is_empty(), "not one piece is guessed");
    assert_eq!(a.verdict(ip("11.2.3.4")), Verdict::UnderReview);
    let review = a.review(ACME, &[]).unwrap();
    assert!(review.unprotected.contains(&span("11.0.0.0/8")));
}

/// A network named beside the default route that already holds it was named
/// for itself.
#[test]
fn a_network_inside_the_default_route_is_specific() {
    let mut a = registered(FULL);
    policy(
        &mut a,
        1,
        FULL,
        &["0.0.0.0/1", "11.0.0.0/8", "10.0.0.0/8"].map(target),
    )
    .unwrap();
    assert!(!a.may_go_direct(ip("11.2.3.4")));
    assert!(!a.may_go_direct(ip("10.2.3.4")));
    assert!(a.review(ACME, &[]).is_err(), "nothing to decide");
}

#[test]
fn private_networks_do_not_count_towards_the_limit() {
    let mut a = registered(TERMS);
    let private = [
        "10.0.0.0/8",
        "172.16.0.0/12",
        "192.168.0.0/16",
        "100.64.0.0/10",
        "fd40::/16",
    ];
    policy(&mut a, 1, TERMS, &private.map(target)).unwrap();
    assert_eq!(a.kept().len(), private.len());
    assert_eq!(Taken::by(&[span("10.0.0.0/8")]), Taken::default());
    assert_eq!(Taken::by(&[span("11.0.0.0/8")]).v4, WIDEST.v4);
}

#[test]
fn ranges_that_overlap_count_once_across_tunnels() {
    let all = [span("11.0.0.0/8"), span("11.0.0.0/9"), span("11.64.0.0/10")];
    assert_eq!(Taken::by(&all).v4, WIDEST.v4);
    let mut a = registered(TERMS);
    for (n, wide) in ["11.0.0.0/8", "12.0.0.0/8", "13.0.0.0/8", "14.0.0.0/8"]
        .iter()
        .enumerate()
    {
        let owner = if n % 2 == 0 { ACME } else { GLOBEX };
        a.protect(Request(10 + n as u64), owner, &[target(wide)])
            .unwrap();
    }
    a.protect(Request(20), ACME, &[target("11.1.0.0/16")])
        .unwrap();
    assert_eq!(
        a.protect(Request(21), ACME, &[target("198.51.100.0/24")]),
        Err(Refused::TooMuch),
        "GLOBEX's count too"
    );
    a.protect(Request(22), ACME, &[Target::host(ELSEWHERE)])
        .unwrap();
    a.protect(Request(23), ACME, &[target("2001:db8::/32")])
        .unwrap();
    assert!(!a.may_go_direct(ELSEWHERE), "a host always fits");
}

#[test]
fn the_limit_holds_for_each_address_family() {
    let mut a = registered(TERMS);
    let four = ["2001::/16", "2002::/16", "2003::/16", "2004::/16"];
    a.protect(Request(1), ACME, &four.map(target)).unwrap();
    assert_eq!(
        a.protect(Request(2), ACME, &[target("2005::/48")]),
        Err(Refused::TooMuch)
    );
    a.protect(Request(3), ACME, &[target("198.51.100.0/24")])
        .unwrap();
}

/// Four fit exactly, and one more address doesn't.
fn over_the_limit(source: Source) -> Authority {
    let mut a = registered(TERMS);
    a.protect(Request(1), GLOBEX, &[target("11.0.0.0/8")])
        .unwrap();
    let four = [
        "12.0.0.0/8",
        "13.0.0.0/8",
        "14.0.0.0/8",
        "198.51.100.0/24",
        "10.40.0.0/16",
        "192.0.2.3",
    ];
    a.propose(
        Request(2),
        &proposal(ACME, TERMS, source, &four.map(target)),
    )
    .unwrap();
    a
}

#[test]
fn what_goes_over_the_limit_is_shown_and_not_sent_direct_by_crake() {
    for source in [
        Source::Policy,
        Source::Added,
        Source::Pinned,
        Source::Learned,
    ] {
        let a = over_the_limit(source);
        assert!(!a.may_go_direct(ip("11.2.3.4")), "what was there stays");
        assert!(!a.may_go_direct(ip("10.40.0.1")) && !a.may_go_direct(HOST));
        let held = ip("198.51.100.7");
        assert_eq!(a.verdict(held), Verdict::UnderReview, "{source:?}");
        assert!(!a.may_go_direct(held) && !a.may_release(&[held]));
        let review = a.review(ACME, &[]).unwrap();
        let shown = ["12.0.0.0/8", "13.0.0.0/8", "14.0.0.0/8", "198.51.100.0/24"];
        assert_eq!(review.unprotected, shown.map(span));
    }
}

#[test]
fn a_review_protects_what_was_chosen_and_says_what_was_not() {
    let mut a = over_the_limit(Source::Policy);
    assert_eq!(
        a.review(
            ACME,
            &["12.0.0.0/8", "13.0.0.0/8", "14.0.0.0/8", "198.51.100.0/24"].map(target)
        ),
        Err(Refused::TooMuch)
    );
    assert_eq!(
        a.review(ACME, &[target("203.0.113.0/24")]),
        Err(Refused::NotProtected),
        "never proposed"
    );
    let review = a
        .review(ACME, &["12.0.0.0/8", "198.51.100.0/24"].map(target))
        .unwrap();
    assert_eq!(review.unprotected, ["13.0.0.0/8", "14.0.0.0/8"].map(span));
    a.settle(&review, None).unwrap();
    assert!(!a.may_go_direct(ip("198.51.100.7")));
    assert_eq!(a.verdict(ip("13.0.0.1")), Verdict::Unprotected, "agreed");
    assert_eq!(a.settle(&review, None), Err(Refused::Stale), "good once");
}

#[test]
fn a_review_is_stale_after_any_change_and_its_say_ends_with_new_terms() {
    let mut a = over_the_limit(Source::Policy);
    let review = a.review(ACME, &[]).unwrap();
    a.protect(Request(9), GLOBEX, &[Target::host(ELSEWHERE)])
        .unwrap();
    assert_eq!(a.settle(&review, None), Err(Refused::Stale));
    let review = a.review(ACME, &[]).unwrap();
    a.settle(&review, None).unwrap();
    let four = proposal(ACME, TERMS, Source::Policy, &["12.0.0.0/8"].map(target));
    a.propose(Request(10), &four).unwrap();
    assert_eq!(
        a.verdict(ip("13.0.0.1")),
        Verdict::Unprotected,
        "not asked again"
    );
    let newer = Terms {
        policy: Revision(2),
        ..TERMS
    };
    a.register(ACME, newer).unwrap();
    assert_eq!(a.verdict(ip("13.0.0.1")), Verdict::UnderReview);
}

#[test]
fn leaving_its_networks_out_takes_an_administrator() {
    let managed = Terms {
        managed: true,
        ..TERMS
    };
    let mut a = registered(managed);
    let five = [
        "11.0.0.0/8",
        "12.0.0.0/8",
        "13.0.0.0/8",
        "14.0.0.0/8",
        "15.0.0.0/8",
    ];
    policy(&mut a, 1, managed, &five.map(target)).unwrap();
    let review = a.review(ACME, &five.map(target)[..4]).unwrap();
    assert_eq!(a.settle(&review, None), Err(Refused::NeedsAdministrator));
    let other = a.review(ACME, &[]).unwrap();
    let wrong = Approval::by_administrator(&other);
    assert_eq!(a.settle(&review, Some(&wrong)), Err(Refused::Stale));
    a.settle(&review, Some(&Approval::by_administrator(&review)))
        .unwrap();
    assert_eq!(a.verdict(ip("15.0.0.1")), Verdict::Unprotected);
}

/// A split tunnel's policy is protected and not routed up front: a host in
/// it is tried through the tunnel alone, and goes through once learned.
#[test]
fn a_split_tunnels_policy_is_learned_through_it_only() {
    let mut a = registered(TERMS);
    policy(&mut a, 1, TERMS, &["198.51.100.0/24"].map(target)).unwrap();
    let host = ip("198.51.100.7");
    assert_eq!(a.may_try(host), None, "not up");
    a.up(ACME, TERMS, Instance(1)).unwrap();
    assert_eq!(a.verdict(host), Verdict::Denied(Why::NotLearned));
    assert!(!a.may_go_direct(host));
    assert_eq!(a.may_try(host), Some(Instance(1)));
    a.protect(Request(2), ACME, &[Target::host(host)]).unwrap();
    assert_eq!(a.verdict(host), Verdict::Through(Instance(1)));
    let beside = ip("198.51.100.8");
    assert_eq!(a.verdict(beside), Verdict::Denied(Why::NotLearned));
    assert_eq!(a.may_try(ELSEWHERE), None, "nobody's");
}

#[test]
fn a_tunnel_made_split_stops_routing_what_only_its_policy_named() {
    let mut a = registered(FULL);
    policy(&mut a, 1, FULL, &["198.51.100.0/24"].map(target)).unwrap();
    a.register(ACME, TERMS).unwrap();
    a.up(ACME, TERMS, Instance(1)).unwrap();
    assert_eq!(
        a.verdict(ip("198.51.100.7")),
        Verdict::Denied(Why::NotLearned)
    );
}

#[test]
fn a_route_hint_protects_and_routes_nothing() {
    let mut a = registered(TERMS);
    let hint = proposal(ACME, TERMS, Source::Hint, &["198.51.100.0/24"].map(target));
    a.propose(Request(1), &hint).unwrap();
    assert_eq!(a.verdict(ip("198.51.100.7")), Verdict::Unprotected);
    assert_eq!(a.hints(ACME), [target("198.51.100.0/24")]);
}

#[test]
fn a_policy_from_older_terms_or_an_unknown_tunnel_is_refused() {
    let mut a = registered(TERMS);
    let net = ["198.51.100.0/24"];
    assert_eq!(
        policy(&mut a, 1, FULL, &net.map(target)),
        Err(Refused::Stale)
    );
    let unknown = proposal(Tunnel(9), TERMS, Source::Policy, &net.map(target));
    assert_eq!(a.propose(Request(1), &unknown), Err(Refused::UnknownTunnel));
    policy(&mut a, 1, TERMS, &net.map(target)).unwrap();
    policy(&mut a, 1, TERMS, &net.map(target)).unwrap();
    assert_eq!(
        policy(&mut a, 1, TERMS, &["10.0.0.0/8"].map(target)),
        Err(Refused::RequestReused)
    );
}

/// Two companies use 10.0.0.0/8. The second's policy is protected around
/// what the first has: nothing in it is left to go direct.
#[test]
fn a_policy_is_protected_around_what_is_another_tunnels() {
    let mut a = registered(TERMS);
    a.protect(Request(1), GLOBEX, &[target("10.1.2.3")])
        .unwrap();
    a.up(GLOBEX, TERMS, Instance(1)).unwrap();
    policy(&mut a, 2, TERMS, &["10.0.0.0/8"].map(target)).unwrap();
    assert_eq!(a.verdict(ip("10.1.2.3")), Verdict::Through(Instance(1)));
    for addr in ["10.0.0.0", "10.1.2.2", "10.1.2.4", "10.255.255.255"] {
        assert!(!a.may_go_direct(ip(addr)), "{addr}");
    }
    let pinned = proposal(ACME, TERMS, Source::Pinned, &["10.1.0.0/16"].map(target));
    assert_eq!(
        a.propose(Request(3), &pinned),
        Err(Refused::Contested),
        "asked for by a person: refused whole"
    );
}

/// The gateway says the same at every connection: what the person did since
/// stands.
#[test]
fn the_same_policy_again_undoes_nothing() {
    let mut a = registered(FULL);
    policy(&mut a, 1, FULL, &["198.51.100.0/24"].map(target)).unwrap();
    a.up(ACME, FULL, Instance(1)).unwrap();
    let host = ip("198.51.100.7");
    let offer = a.offer(Target::host(host)).unwrap();
    a.authorize(&offer).unwrap();
    policy(&mut a, 2, FULL, &["198.51.100.0/24"].map(target)).unwrap();
    assert_eq!(a.verdict(host), Verdict::Direct);
    a.end(Request(3), ACME, target("198.51.100.0/24"), Ended::Unpinned)
        .unwrap();
    policy(&mut a, 4, FULL, &["198.51.100.0/24"].map(target)).unwrap();
    assert_eq!(a.verdict(ip("198.51.100.8")), Verdict::Denied(Why::Ended));
    policy(&mut a, 5, FULL, &["198.51.0.0/16"].map(target)).unwrap();
    assert!(!a.may_go_direct(host), "a new network ends it");
}

/// `WIDEST` is what craked refuses to route anything wider than.
#[test]
fn the_widest_range_is_crakeds_own() {
    for at in ["11.0.0.0/8", "2001::/16"] {
        assert!(target(at).check_routable().is_ok());
    }
    for over in ["10.0.0.0/7", "2000::/15"] {
        assert!(target(over).check_routable().is_err());
    }
    let widest = [span("11.0.0.0/8"), span("2001::/16")];
    assert_eq!(Taken::by(&widest), WIDEST);
}

const FIVE: [&str; 5] = [
    "11.0.0.0/8",
    "12.0.0.0/8",
    "13.0.0.0/8",
    "14.0.0.0/8",
    "15.0.0.0/8",
];

/// One company's network left out says nothing about another's.
#[test]
fn leaving_a_network_out_is_one_tunnels_decision() {
    let mut a = registered(FULL);
    policy(&mut a, 1, FULL, &FIVE.map(target)).unwrap();
    let review = a.review(ACME, &[]).unwrap();
    a.settle(&review, None).unwrap();
    assert_eq!(a.verdict(ip("11.2.3.4")), Verdict::Unprotected);
    let its = proposal(GLOBEX, TERMS, Source::Policy, &FIVE.map(target));
    a.propose(Request(2), &its).unwrap();
    assert_eq!(a.verdict(ip("11.2.3.4")), Verdict::UnderReview);
}

#[test]
fn a_decision_on_a_part_is_not_asked_again() {
    let mut a = registered(FULL);
    policy(&mut a, 1, FULL, &FIVE.map(target)).unwrap();
    let review = a.review(ACME, &[target("11.0.0.0/9")]).unwrap();
    a.settle(&review, None).unwrap();
    assert!(!a.is_under_review());
    policy(&mut a, 2, FULL, &FIVE.map(target)).unwrap();
    assert!(!a.is_under_review(), "the same push, decided");
    assert_eq!(a.verdict(ip("11.200.3.4")), Verdict::Unprotected);
    let off = Verdict::Denied(Why::TunnelNotUp);
    assert_eq!(a.verdict(ip("11.2.3.4")), off);
}

/// A public network beside the default route may be one of its pieces, and
/// only of the same address family's.
#[test]
fn a_network_beside_a_default_route_waits_for_a_review() {
    let mut a = registered(FULL);
    let beside = ["0.0.0.0/1", "198.51.100.0/24", "2001:db8::/32"];
    policy(&mut a, 1, FULL, &beside.map(target)).unwrap();
    assert_eq!(a.verdict(ip("198.51.100.7")), Verdict::UnderReview);
    let kept: Vec<_> = a.kept().iter().map(|k| k.span).collect();
    assert_eq!(kept, [span("2001:db8::/32")], "IPv6 has no default");
    let left_out: Vec<_> = a.left_out(ACME).iter().map(|l| l.why).collect();
    assert_eq!(left_out, [NotTaken::TooWide]);
}

#[test]
fn too_much_ipv6_does_not_hold_ipv4() {
    let mut a = registered(TERMS);
    let many = [
        "2001::/16",
        "2002::/16",
        "2003::/16",
        "2004::/16",
        "2005::/16",
        "198.51.100.0/24",
    ];
    policy(&mut a, 1, TERMS, &many.map(target)).unwrap();
    assert_eq!(a.verdict(ip("2001::1")), Verdict::UnderReview);
    let net = Verdict::Denied(Why::NotLearned);
    a.up(ACME, TERMS, Instance(1)).unwrap();
    assert_eq!(a.verdict(ip("198.51.100.7")), net);
}

/// A person who asks for too wide a range is told, not half served.
#[test]
fn a_wish_with_a_range_too_wide_is_refused_whole() {
    let mut a = registered(TERMS);
    let wish = ["198.51.100.0/24", "0.0.0.0/1"].map(target);
    let wish = proposal(ACME, TERMS, Source::Pinned, &wish);
    assert_eq!(a.propose(Request(1), &wish), Err(Refused::Unroutable));
    assert!(a.kept().is_empty());
}

#[test]
fn what_a_smaller_policy_protects_is_no_longer_under_review() {
    let mut a = registered(TERMS);
    policy(&mut a, 1, TERMS, &FIVE.map(target)).unwrap();
    policy(&mut a, 2, TERMS, &["11.0.0.0/8"].map(target)).unwrap();
    let left = a.review(ACME, &[]).unwrap().unprotected;
    assert_eq!(left.len(), FIVE.len() - 1);
    assert!(!left.contains(&span("11.0.0.0/8")));
}

#[test]
fn protecting_all_of_its_networks_takes_nobody_else() {
    let managed = Terms {
        managed: true,
        ..TERMS
    };
    let mut a = registered(managed);
    let beside = ["0.0.0.0/1", "198.51.100.0/24"].map(target);
    policy(&mut a, 1, managed, &beside).unwrap();
    let all = a.review(ACME, &[target("198.51.100.0/24")]).unwrap();
    a.settle(&all, None).unwrap();
    assert!(!a.may_go_direct(ip("198.51.100.7")));
}

/// Two tunnels had it: neither may be tried until someone decides.
#[test]
fn a_contested_address_is_tried_through_nobody() {
    let mut a = registered(TERMS);
    let kept = |owner| Kept {
        span: Span::host(HOST),
        owner,
        managed: false,
    };
    a.adopt(&[kept(ACME), kept(GLOBEX)]);
    a.up(ACME, TERMS, Instance(1)).unwrap();
    a.up(GLOBEX, TERMS, Instance(2)).unwrap();
    assert_eq!(a.verdict(HOST), Verdict::Denied(Why::Contested));
    assert_eq!(a.may_try(HOST), None);
}

/// Found on disk alone, then named by the policy again.
#[test]
fn a_policy_routes_again_what_was_only_found() {
    let mut a = registered(FULL);
    a.adopt(&[Kept {
        span: span("198.51.100.0/24"),
        owner: ACME,
        managed: false,
    }]);
    a.up(ACME, FULL, Instance(1)).unwrap();
    let host = ip("198.51.100.7");
    assert_eq!(a.verdict(host), Verdict::Denied(Why::Ended));
    policy(&mut a, 1, FULL, &["198.51.100.0/24"].map(target)).unwrap();
    assert_eq!(a.verdict(host), Verdict::Through(Instance(1)));
}
