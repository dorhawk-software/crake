//! The approved pictures' checks (design/proposals/why-a-name-fails.html,
//! A), for demo mode and the tests.

use std::time::Duration;

use crake_proto::check::{
    Because, Check, Domain, Found, Host, Question, Reached, Said, Try, Tunnel, USUAL_PORT, Unasked,
    Way, When,
};

fn host(name: &str) -> Host {
    Host(name.to_owned())
}

/// `git.acme.internal`: ACME's DNS knows it, and it answers through ACME.
// literal: the pictures' addresses and times
pub(crate) fn works() -> Check {
    let acme = || Tunnel("ACME".into());
    let address = std::net::Ipv4Addr::new(10, 40, 3, 21).into();
    Check {
        host: host("git.acme.internal"),
        port: USUAL_PORT,
        aside: false,
        because: Because::Domain(Domain("acme.internal".into()), acme()),
        asked: vec![Question {
            whose: Way::Through(acme()),
            servers: vec![std::net::Ipv4Addr::new(10, 40, 0, 53).into()],
            said: Said::Addresses(vec![address]),
            took: Duration::from_millis(31),
        }],
        tried: vec![Try {
            way: Way::Through(acme()),
            address,
            reached: Reached::Answers,
            took: Duration::from_millis(38),
        }],
        found: Found::Goes(Way::Through(acme()), When::Now),
    }
}

/// `portal.nordbank.example`: Nordbank's DNS doesn't answer.
// literal: the pictures' addresses and times
pub(crate) fn fails() -> Check {
    let nordbank = || Tunnel("Nordbank".into());
    Check {
        host: host("portal.nordbank.example"),
        port: USUAL_PORT,
        aside: false,
        because: Because::Domain(Domain("nordbank.example".into()), nordbank()),
        asked: vec![Question {
            whose: Way::Through(nordbank()),
            servers: vec![std::net::Ipv4Addr::new(10, 60, 0, 53).into()],
            said: Said::Silent,
            took: Duration::from_secs(3),
        }],
        tried: Vec::new(),
        found: Found::DnsSilent(Way::Through(nordbank())),
    }
}

/// `expenses.acme.example`, while Crake has stepped aside.
// literal: the pictures' addresses and times
pub(crate) fn aside() -> Check {
    Check {
        host: host("expenses.acme.example"),
        port: USUAL_PORT,
        aside: true,
        because: Because::Anyone,
        asked: vec![Question {
            whose: Way::Direct,
            servers: vec![std::net::Ipv4Addr::new(192, 168, 1, 1).into()],
            said: Said::NoSuchName,
            took: Duration::from_millis(12),
        }],
        tried: Vec::new(),
        found: Found::Unasked(Unasked::Aside),
    }
}

/// The longest there is to say: Crake stepped aside, and each of several
/// tunnels asked and tried.
// literal: made up for the test
#[cfg(test)]
pub(crate) fn longest(typed_text: &str) -> Check {
    let tunnel = || Tunnel("Nordbank production (Frankfurt)".into());
    let way = || Way::Through(tunnel());
    let address = std::net::Ipv6Addr::new(0x2001, 0xdb8, 0x1234, 0x5678, 1, 2, 3, 4).into();
    let question = Question {
        whose: way(),
        said: Said::Addresses(vec![address]),
        ..works().asked[0].clone()
    };
    let tried = Try {
        way: way(),
        address,
        reached: Reached::Silent,
        took: Duration::from_secs(3),
    };
    Check {
        host: host(typed_text),
        aside: true,
        asked: vec![question; 3],
        tried: vec![tried; 3],
        found: Found::Quiet(way()),
        ..works()
    }
}

/// Demo mode's answer: the sample of that name, or a name nobody knows.
pub(crate) fn of(typed_text: &str) -> Check {
    let samples = [works(), fails(), aside()];
    let sample = samples.into_iter().find(|c| c.host.0 == typed_text);
    sample.unwrap_or_else(|| Check {
        host: host(typed_text),
        aside: false,
        found: Found::NoSuchName,
        ..aside()
    })
}
