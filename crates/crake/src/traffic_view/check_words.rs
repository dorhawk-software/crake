//! What a check says ("Check a host"; design/proposals/why-a-name-fails.html,
//! A): each step's row, why those servers were asked, what it comes to and
//! what to do. Words only; `check` draws them.

use crake_proto::check::{
    Because, Check, Domain, Found, Question, Reached, Said, Try, Tunnel, Unasked, Way, When,
};

/// A step's row: who, what came of it, how long it took.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Row {
    pub who_label: String,
    pub came: Came,
    pub took_label: String,
}

/// What came of a step, by how it's set.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Came {
    Address(String),
    Wording(String),
}

/// What a check comes to, and what to do about it.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Verdict {
    pub sentence: String,
    pub advice_text: Option<String>,
    /// Whoever runs the tunnel could use the result.
    pub to_send: bool,
}

/// Said first while Crake has stepped aside (issue #39).
pub(super) const ASIDE: &str = "Crake has stepped aside for names outside your tunnels.";
pub(super) const ASIDE_WHY: &str = "This network\u{2019}s DNS doesn\u{2019}t answer through Crake, so the computer asks it directly. Crake tries again within 2\u{a0}minutes.";

pub(super) fn question(q: &Question) -> Row {
    let came = match &q.said {
        Said::Addresses(found) => Came::Address(found[0].to_string()),
        Said::NoAddress => Came::Wording("No address".into()),
        Said::NoSuchName => Came::Wording("No such name".into()),
        Said::Refused => Came::Wording("Refused".into()),
        Said::Silent => Came::Wording("No answer".into()),
    };
    Row {
        who_label: dns_of(&q.whose),
        came,
        took_label: crate::log_view::race_time(q.took),
    }
}

pub(super) fn tried(t: &Try, port: u16) -> Row {
    let who = match &t.way {
        Way::Direct => "Directly".to_owned(),
        Way::Through(tunnel) => format!("Through {tunnel}"),
    };
    let came = match t.reached {
        Reached::Answers => format!("Port {port} answers"),
        Reached::Refused => format!("Port {port} is closed"),
        Reached::Unreachable => "No way there".to_owned(),
        Reached::Silent => "No answer".to_owned(),
    };
    Row {
        who_label: who,
        came: Came::Wording(came),
        took_label: crate::log_view::race_time(t.took),
    }
}

fn dns_of(way: &Way) -> String {
    match way {
        Way::Direct => "Your network\u{2019}s DNS".to_owned(),
        Way::Through(tunnel) => format!("{tunnel}\u{2019}s DNS"),
    }
}

/// Why those servers were asked, where it isn't plain.
pub(super) fn because(check: &Check) -> Option<String> {
    if check.asked.is_empty() {
        return None;
    }
    Some(match &check.because {
        Because::Address => return None,
        Because::Domain(domain, tunnel) => {
            format!("{domain} is one of {tunnel}\u{2019}s names, so only {tunnel} is asked.")
        }
        Because::Added(tunnel) => {
            format!("You added it to {tunnel}, so {tunnel} is asked first.")
        }
        Because::Everything(tunnel) => {
            format!("{tunnel} takes all traffic, so only {tunnel} is asked.")
        }
        Because::Never => "It\u{2019}s on your list of what never goes through a tunnel, so only \
             your network is asked."
            .to_owned(),
        Because::LeftOut(tunnel) => format!(
            "It\u{2019}s on your list of what never goes through {tunnel}, so only your network \
             is asked."
        ),
        Because::Anyone => return tunnels_too(&check.asked),
    })
}

/// A name that's nobody's: the tunnels were asked after the network.
fn tunnels_too(asked: &[Question]) -> Option<String> {
    let [network, _, ..] = asked else {
        return None;
    };
    (network.said == Said::NoSuchName)
        .then(|| "Your network doesn\u{2019}t know it, so your tunnels are asked.".to_owned())
}

/// What the check comes to. `some_off`: a tunnel that wasn't asked, being
/// off, may know a name nobody else does.
pub(super) fn verdict(check: &Check, some_off: bool) -> Verdict {
    match &check.found {
        Found::Goes(way, when) => goes(way, *when),
        Found::Quiet(Way::Through(tunnel)) => Verdict {
            sentence: format!("The host doesn\u{2019}t answer through {tunnel}."),
            advice_text: Some(format!(
                "It may be off, or closed to you. If it should answer, send the result to \
                 {tunnel}\u{2019}s IT."
            )),
            to_send: true,
        },
        Found::Quiet(Way::Direct) => plain(
            no_answer(&check.tried),
            "It may be off, or closed to this computer.",
        ),
        Found::DnsSilent(way) => dns_silent(way),
        Found::DnsRefused(way) => dns_refused(way),
        Found::NoAddress => plain(
            "The name exists, but has no address.",
            "Check how it\u{2019}s written.",
        ),
        Found::NoSuchName => plain(
            "No DNS asked knows this name.",
            if some_off {
                "Check how it\u{2019}s written. A tunnel that\u{2019}s off may know it."
            } else {
                "Check how it\u{2019}s written."
            },
        ),
        Found::Unasked(why) => unasked(why),
    }
}

fn unasked(why: &Unasked) -> Verdict {
    match why {
        Unasked::Setting => plain(
            "A tunnel may know this name.",
            "Your tunnels aren\u{2019}t asked: \u{201c}Find unknown names through your \
             tunnels\u{201d} is off in Settings, Names.",
        ),
        Unasked::Aside => plain(
            "A tunnel may know this name.",
            "It may open once Crake answers again.",
        ),
        Unasked::Off(domain, tunnel) => plain(
            format!("{tunnel} is off."),
            format!(
                "{} Switch {tunnel} on, then check again.",
                owned(domain, tunnel)
            ),
        ),
        Unasked::Connecting(domain, tunnel) => plain(
            format!("{tunnel} is still connecting."),
            format!("{} Check again once it\u{2019}s up.", owned(domain, tunnel)),
        ),
    }
}

/// A verdict nobody but the person can use.
fn plain(sentence: impl Into<String>, advice_text: impl Into<String>) -> Verdict {
    Verdict {
        sentence: sentence.into(),
        advice_text: Some(advice_text.into()),
        to_send: false,
    }
}

fn owned(domain: &Domain, tunnel: &Tunnel) -> String {
    format!("{domain} is one of {tunnel}\u{2019}s names.")
}

fn goes(way: &Way, when: When) -> Verdict {
    let Way::Through(tunnel) = way else {
        return Verdict {
            sentence: "It goes directly.".into(),
            advice_text: None,
            to_send: false,
        };
    };
    let (sentence, advice_text) = match when {
        When::Now => (format!("It goes through {tunnel}."), None),
        When::Opened => (format!("It would go through {tunnel}."), None),
        When::Asked => (
            format!("It would go through {tunnel}, once you say so."),
            Some(format!("{tunnel} is set to ask you first.")),
        ),
    };
    Verdict {
        sentence,
        advice_text,
        to_send: false,
    }
}

/// "The host doesn't answer, directly or through ACME."
fn no_answer(tried: &[Try]) -> String {
    // practices-allow types: the tunnels' names, joined at once
    let through: Vec<String> = tried
        .iter()
        .filter_map(|t| match &t.way {
            Way::Through(tunnel) => Some(tunnel.to_string()),
            Way::Direct => None,
        })
        .collect();
    if through.is_empty() {
        return "The host doesn\u{2019}t answer.".into();
    }
    let tunnels = crate::browser_dns::and_list(&through);
    format!("The host doesn\u{2019}t answer, directly or through {tunnels}.")
}

fn dns_silent(way: &Way) -> Verdict {
    match way {
        Way::Through(tunnel) => Verdict {
            sentence: format!("{tunnel} is connected, but its DNS is silent."),
            advice_text: Some(format!(
                "Try again in a minute. If it stays like this, send the result to \
                 {tunnel}\u{2019}s IT."
            )),
            to_send: true,
        },
        Way::Direct => plain(
            "Your network\u{2019}s DNS is silent.",
            "Other names may not open either. Check that you\u{2019}re online, then try again.",
        ),
    }
}

fn dns_refused(way: &Way) -> Verdict {
    let sentence = format!("{} won\u{2019}t answer for this name.", dns_of(way));
    match way {
        Way::Through(tunnel) => Verdict {
            sentence,
            advice_text: Some(format!(
                "If you need it, send the result to {tunnel}\u{2019}s IT."
            )),
            to_send: true,
        },
        Way::Direct => plain(sentence, "Try again in a minute."),
    }
}

/// What a check can't see: browsers that ask an encrypted DNS of their own.
// practices-allow types: the browsers' names, as the model has them
pub(super) fn browsers(names: &[String], because: &Because) -> Option<String> {
    if *because == Because::Address {
        return None;
    }
    let who = crate::browser_dns::and_list(names);
    match names {
        [] => None,
        [_] => Some(format!(
            "{who} looks names up itself (DNS over HTTPS) and may get another answer."
        )),
        _ => Some(format!(
            "{who} look names up themselves (DNS over HTTPS) and may get another answer."
        )),
    }
}

/// "Copy this result": the whole of it, for whoever runs the tunnel.
pub(super) fn copied(check: &Check, time_text: &str) -> String {
    let mut lines = vec![format!(
        "{}, port {}, checked by Crake {} on {time_text}.",
        check.host,
        check.port,
        env!("CARGO_PKG_VERSION")
    )];
    if check.aside {
        lines.push(format!("{ASIDE} {ASIDE_WHY}"));
    }
    lines.extend(check.asked.iter().map(|q| {
        // practices-allow types: the servers' addresses, joined at once
        let servers: Vec<String> = q.servers.iter().map(ToString::to_string).collect();
        step(question(q), &servers.join(", "))
    }));
    lines.extend(because(check));
    lines.extend(
        check
            .tried
            .iter()
            .map(|t| step(tried(t, check.port), &t.address.to_string())),
    );
    lines.push(verdict(check, false).sentence);
    lines.join("\n")
}

/// "Nordbank's DNS (10.60.0.53): No answer, 3 s".
fn step(row: Row, address_text: &str) -> String {
    let (Came::Address(came) | Came::Wording(came)) = row.came;
    format!(
        "{} ({address_text}): {came}, {}",
        row.who_label, row.took_label
    )
}

#[cfg(test)]
mod tests {
    use super::super::check_samples as samples;
    use super::*;

    fn acme() -> Tunnel {
        Tunnel("ACME".into())
    }

    fn with(found: Found) -> Check {
        Check {
            found,
            ..samples::works()
        }
    }

    /// The approved pictures' words (why-a-name-fails.html, A).
    #[test]
    fn the_pictures_words() {
        let works = samples::works();
        let row = question(&works.asked[0]);
        assert_eq!(row.who_label, "ACME\u{2019}s DNS");
        assert_eq!(row.came, Came::Address("10.40.3.21".into()));
        assert_eq!(row.took_label, "31\u{a0}ms");
        assert_eq!(
            because(&works).unwrap(),
            "acme.internal is one of ACME\u{2019}s names, so only ACME is asked."
        );
        let row = tried(&works.tried[0], works.port);
        assert_eq!(row.who_label, "Through ACME");
        assert_eq!(row.came, Came::Wording("Port 443 answers".into()));
        assert_eq!(verdict(&works, false).sentence, "It goes through ACME.");

        let fails = verdict(&samples::fails(), false);
        assert_eq!(
            fails.sentence,
            "Nordbank is connected, but its DNS is silent."
        );
        assert!(fails.to_send);

        let aside = samples::aside();
        assert!(aside.aside);
        let said = verdict(&aside, false);
        assert_eq!(said.sentence, "A tunnel may know this name.");
        assert_eq!(
            said.advice_text.unwrap(),
            "It may open once Crake answers again."
        );
    }

    #[test]
    fn a_host_not_routed_yet_would_go() {
        let said = |way, when| verdict(&with(Found::Goes(way, when)), false).sentence;
        let through = || Way::Through(acme());
        assert_eq!(said(Way::Direct, When::Now), "It goes directly.");
        assert_eq!(said(through(), When::Opened), "It would go through ACME.");
        assert_eq!(
            said(through(), When::Asked),
            "It would go through ACME, once you say so."
        );
    }

    #[test]
    fn what_to_do_is_said_for_every_failure() {
        let domain = || Domain("acme.internal".into());
        let all = [
            Found::Quiet(Way::Direct),
            Found::Quiet(Way::Through(acme())),
            Found::DnsSilent(Way::Direct),
            Found::DnsSilent(Way::Through(acme())),
            Found::DnsRefused(Way::Direct),
            Found::DnsRefused(Way::Through(acme())),
            Found::NoAddress,
            Found::NoSuchName,
            Found::Unasked(Unasked::Setting),
            Found::Unasked(Unasked::Aside),
            Found::Unasked(Unasked::Off(domain(), acme())),
            Found::Unasked(Unasked::Connecting(domain(), acme())),
        ];
        for found in all {
            let said = verdict(&with(found.clone()), false);
            let advice = said
                .advice_text
                .unwrap_or_else(|| panic!("{found:?}: no advice"));
            assert_eq!(
                said.to_send,
                advice.contains("ACME\u{2019}s IT"),
                "{found:?}"
            );
        }
    }

    #[test]
    fn a_host_silent_every_way_names_the_ways() {
        let mut check = with(Found::Quiet(Way::Direct));
        check.tried.push(Try {
            way: Way::Direct,
            ..check.tried[0].clone()
        });
        assert_eq!(
            verdict(&check, false).sentence,
            "The host doesn\u{2019}t answer, directly or through ACME."
        );
        check.tried.remove(0);
        assert_eq!(
            verdict(&check, false).sentence,
            "The host doesn\u{2019}t answer."
        );
    }

    /// The name, the server's address and the time, for the tunnel's IT.
    #[test]
    fn the_copy_has_what_it_needs() {
        let copy = copied(&samples::fails(), "1 January 2027 at 13:24");
        for part in [
            "portal.nordbank.example, port 443",
            "1 January 2027 at 13:24",
            "Nordbank\u{2019}s DNS (10.60.0.53): No answer, 3\u{a0}s",
            "its DNS is silent.",
        ] {
            assert!(copy.contains(part), "{part} in {copy}");
        }
    }

    #[test]
    fn a_browser_with_its_own_dns_is_named() {
        let names = ["Firefox".to_owned(), "Chrome".to_owned()];
        let works = samples::works();
        assert_eq!(browsers(&[], &works.because), None);
        assert!(
            browsers(&names[..1], &works.because)
                .unwrap()
                .contains("Firefox looks names up itself")
        );
        assert!(
            browsers(&names, &works.because)
                .unwrap()
                .contains("Firefox and Chrome look names up themselves")
        );
    }
}
