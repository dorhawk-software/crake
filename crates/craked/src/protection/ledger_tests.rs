//! What each event means for a protected destination.

use super::ledger::Authority;
use super::*;

const GLOBEX: Tunnel = Tunnel(2);
const NET: &str = "198.51.100.0/24";
const IN_NET: IpAddr = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 7));

/// ACME up as instance 1, with a host, an IPv6 host and a network.
fn acme() -> Authority {
    let mut a = Authority::default();
    a.register(ACME, TERMS).unwrap();
    a.register(GLOBEX, TERMS).unwrap();
    a.protect(
        Request(1),
        ACME,
        &[Target::host(HOST), Target::host(HOST6), target(NET)],
    )
    .unwrap();
    a.up(ACME, TERMS, Instance(1)).unwrap();
    a
}

#[test]
fn a_tunnels_destinations_go_only_through_it() {
    let a = acme();
    for addr in [HOST, HOST6, IN_NET] {
        assert_eq!(a.verdict(addr), Verdict::Through(Instance(1)), "{addr}");
        assert!(!a.may_go_direct(addr), "{addr}");
    }
    assert_eq!(a.verdict(ELSEWHERE), Verdict::Unprotected);
    assert!(a.may_go_direct(ELSEWHERE));
}

#[test]
fn a_tunnel_that_ends_leaves_its_destinations_blocked() {
    let mut a = acme();
    a.down(ACME, Instance(1)).unwrap();
    for addr in [HOST, HOST6, IN_NET] {
        assert_eq!(a.verdict(addr), Verdict::Denied(Why::TunnelNotUp), "{addr}");
        assert!(!a.may_go_direct(addr), "{addr}");
    }
    assert!(a.may_go_direct(ELSEWHERE), "nothing else is blocked");
}

#[test]
fn ending_the_routing_never_allows_direct() {
    let every = [
        Ended::Expired,
        Ended::Forgotten,
        Ended::Unpinned,
        Ended::AnswersDirectly,
    ];
    for why in every {
        let mut a = acme();
        let every = [Target::host(HOST), Target::host(HOST6), target(NET)];
        for (n, t) in every.iter().enumerate() {
            let request = Request(10 + n as u64);
            a.end(request, ACME, *t, why).unwrap();
        }
        for addr in [HOST, HOST6, IN_NET] {
            assert_eq!(
                a.verdict(addr),
                Verdict::Denied(Why::Ended),
                "{why:?} {addr}"
            );
        }
        assert_eq!(a.remove(ACME), Err(Refused::StillProtecting), "{why:?}");
    }
}

#[test]
fn learned_again_goes_through_again() {
    let mut a = acme();
    a.end(Request(2), ACME, Target::host(HOST), Ended::Forgotten)
        .unwrap();
    a.protect(Request(3), ACME, &[Target::host(HOST)]).unwrap();
    assert_eq!(a.verdict(HOST), Verdict::Through(Instance(1)));
}

#[test]
fn an_ipv4_address_written_as_ipv6_is_the_same_destination() {
    let mut a = acme();
    a.down(ACME, Instance(1)).unwrap();
    assert!(!a.may_go_direct(ip("::ffff:192.0.2.3")));
    a.protect(Request(2), ACME, &[target("::ffff:203.0.113.0/120")])
        .unwrap();
    assert!(!a.may_go_direct(ELSEWHERE));
}

#[test]
fn nothing_blocks_most_of_the_machine() {
    let mut a = acme();
    let too_much = [
        "0.0.0.0/0",
        "0.0.0.0/1",
        "::/1",
        "127.0.0.1",
        "::ffff:127.0.0.1",
        "::ffff:0.0.0.0/96",
        // Around every IPv4 address written as IPv6.
        "::fffe:0:0/95",
    ];
    for (n, wide) in too_much.iter().enumerate() {
        let request = Request(20 + n as u64);
        assert_eq!(
            a.protect(request, ACME, &[target(wide)]),
            Err(Refused::Unroutable),
            "{wide}"
        );
    }
    assert!(a.may_go_direct(ELSEWHERE));
}

#[test]
fn a_destination_of_two_tunnels_is_refused_whole() {
    let mut a = acme();
    let batch = [Target::host(ELSEWHERE), target("198.51.100.0/25")];
    assert_eq!(
        a.protect(Request(2), GLOBEX, &batch),
        Err(Refused::Contested)
    );
    assert_eq!(a.verdict(ELSEWHERE), Verdict::Unprotected, "no half of it");
    assert_eq!(a.verdict(IN_NET), Verdict::Through(Instance(1)));
}

#[test]
fn a_late_word_about_an_earlier_device_changes_nothing() {
    let mut a = acme();
    a.down(ACME, Instance(1)).unwrap();
    a.up(ACME, TERMS, Instance(2)).unwrap();
    assert_eq!(a.down(ACME, Instance(1)), Err(Refused::Stale));
    assert_eq!(a.verdict(HOST), Verdict::Through(Instance(2)));
    a.down(ACME, Instance(2)).unwrap();
    assert_eq!(a.up(ACME, TERMS, Instance(1)), Err(Refused::Stale));
    assert_eq!(a.verdict(HOST), Verdict::Denied(Why::TunnelNotUp));
}

#[test]
fn a_changed_profile_ends_what_the_old_one_was_allowed() {
    for new in [
        Terms {
            config: Revision(2),
            ..TERMS
        },
        Terms {
            policy: Revision(2),
            ..TERMS
        },
    ] {
        let mut a = acme();
        a.register(ACME, new).unwrap();
        assert_eq!(a.verdict(HOST), Verdict::Denied(Why::TunnelNotUp));
        assert_eq!(a.up(ACME, TERMS, Instance(2)), Err(Refused::Stale));
        a.up(ACME, new, Instance(3)).unwrap();
        assert_eq!(a.verdict(HOST), Verdict::Through(Instance(3)));
    }
}

#[test]
fn direct_takes_exactly_what_the_person_agreed_to() {
    let mut a = acme();
    let offer = a.offer(Target::host(IN_NET)).unwrap();
    assert_eq!(offer.owners, [ACME].into());
    assert!(!a.may_go_direct(IN_NET), "shown isn't agreed");
    a.authorize(&offer).unwrap();
    assert_eq!(a.verdict(IN_NET), Verdict::Direct);
    assert!(!a.may_go_direct(ip("198.51.100.8")), "its neighbour stays");
    a.withdraw(Target::host(IN_NET)).unwrap();
    assert_eq!(a.verdict(IN_NET), Verdict::Through(Instance(1)));
    assert_eq!(a.authorize(&offer), Err(Refused::Stale), "good once");
    assert_eq!(a.offer(Target::host(ELSEWHERE)), Err(Refused::NotProtected));
}

#[test]
fn an_offer_is_good_only_for_what_it_showed() {
    let mut a = acme();
    let offer = a.offer(Target::host(HOST)).unwrap();
    a.down(ACME, Instance(1)).unwrap();
    assert_eq!(a.authorize(&offer), Err(Refused::Stale));
    assert!(!a.may_go_direct(HOST));
}

#[test]
fn direct_ends_when_the_tunnel_takes_it_again_or_changes() {
    let mut a = acme();
    let offer = a.offer(Target::host(HOST)).unwrap();
    a.authorize(&offer).unwrap();
    a.protect(Request(2), ACME, &[target("192.0.2.0/24")])
        .unwrap();
    assert!(!a.may_go_direct(HOST), "taken again");
    let offer = a.offer(Target::host(HOST)).unwrap();
    a.authorize(&offer).unwrap();
    a.register(
        ACME,
        Terms {
            policy: Revision(2),
            ..TERMS
        },
    )
    .unwrap();
    assert!(!a.may_go_direct(HOST), "changed");
}

#[test]
fn what_it_manages_cannot_be_sent_direct() {
    let managed = Terms {
        managed: true,
        ..TERMS
    };
    let mut a = Authority::default();
    a.register(ACME, managed).unwrap();
    a.protect(Request(1), ACME, &[target(NET)]).unwrap();
    assert_eq!(a.offer(Target::host(IN_NET)), Err(Refused::Managed));
    a.register(ACME, TERMS).unwrap();
    assert_eq!(
        a.offer(Target::host(IN_NET)),
        Err(Refused::Managed),
        "was IT's"
    );
    // A tunnel IT took over since.
    let mut b = acme();
    b.register(ACME, managed).unwrap();
    assert_eq!(b.offer(Target::host(HOST)), Err(Refused::Managed));
}

#[test]
fn a_repeated_request_is_done_once() {
    let mut a = acme();
    a.end(Request(2), ACME, Target::host(HOST), Ended::Forgotten)
        .unwrap();
    let first = [Target::host(HOST), Target::host(HOST6), target(NET)];
    a.protect(Request(1), ACME, &first).unwrap();
    assert_eq!(
        a.verdict(HOST),
        Verdict::Denied(Why::Ended),
        "a late repeat doesn't undo what came after"
    );
    assert_eq!(
        a.protect(Request(1), ACME, &[Target::host(ELSEWHERE)]),
        Err(Refused::RequestReused)
    );
    assert_eq!(
        a.end(Request(3), ACME, Target::host(ELSEWHERE), Ended::Forgotten),
        Err(Refused::NotProtected)
    );
}

#[test]
fn a_dns_answer_waits_for_all_its_addresses() {
    let mut a = acme();
    assert!(a.may_release(&[HOST, HOST6]));
    assert!(
        !a.may_release(&[HOST, ip("2001:db8::4")]),
        "its IPv6 address isn't known yet"
    );
    a.protect(Request(2), ACME, &[target("2001:db8::4")])
        .unwrap();
    assert!(a.may_release(&[HOST, ip("2001:db8::4")]));
}

/// The filter's list says for every address what `verdict` says for it.
#[test]
fn the_filters_list_agrees_with_every_verdict() {
    let mut a = acme();
    a.protect(Request(2), ACME, &[target("198.51.100.64/26")])
        .unwrap();
    a.end(Request(3), ACME, target(NET), Ended::Unpinned)
        .unwrap();
    let offer = a.offer(target("198.51.100.96/29")).unwrap();
    a.authorize(&offer).unwrap();
    let list = a.effective();
    for last in 0..=255u8 {
        let addr = IpAddr::from([198, 51, 100, last]);
        let host = super::span::Span::host(addr);
        let found: Vec<_> = list.iter().filter(|d| d.span.contains(host)).collect();
        assert_eq!(found.len(), 1, "{addr}: one piece");
        assert_eq!(found[0].verdict, a.verdict(addr), "{addr}");
        let expected = match last {
            96..=103 => Verdict::Direct,
            64..=127 => Verdict::Through(Instance(1)),
            _ => Verdict::Denied(Why::Ended),
        };
        assert_eq!(a.verdict(addr), expected, "{addr}");
    }
}
