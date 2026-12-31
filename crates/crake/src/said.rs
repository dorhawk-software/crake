//! Crake's sentences with their hosts and addresses in mono, as the
//! identity draws them ("Sent git.acme.internal through ACME."). Only for
//! drawing: copied text comes from the model.

use std::ops::Range;

use gpui_kit::prelude::*;
use gpui_kit::{App, FontWeight, StyledText, TextRun, Window};

use crate::theme::{breakable, fonts};

/// A sentence, in the text style of whatever holds it.
#[derive(IntoElement)]
pub struct Said {
    text: String,
    /// Short names the sentence is about ("expert", a container's
    /// "acme-vpn"): hosts too, though nothing in their spelling says so.
    // practices-allow types: names as the sentence writes them, matched against its words
    short_names: Vec<String>,
    /// The words it starts with that stand out ("Ask me:").
    lead: &'static str,
}

pub fn said(text: &str) -> Said {
    Said {
        text: breakable(&apostrophes(text)),
        short_names: Vec::new(),
        lead: "",
    }
}

impl Said {
    /// With its hosts at 13 px in 14 px text, as the tray and Settings'
    /// examples draw them. GPUI text runs share a font size, so the words
    /// wrap together on their baseline; a no-break space ("1 s") holds.
    pub fn small_hosts(self) -> impl IntoElement {
        use gpui_kit::{div, px};
        let hosts = self.hosts();
        let mut line = div().flex().flex_wrap().items_baseline().gap_x(px(4.));
        for word in self.text.split_ascii_whitespace() {
            let start = word.as_ptr() as usize - self.text.as_ptr() as usize;
            let end = start + word.len();
            let Some(host) = hosts.iter().find(|h| h.start >= start && h.end <= end) else {
                line = line.child(div().child(word.to_owned()));
                continue;
            };
            let item = div()
                .flex()
                .min_w_0()
                .items_baseline()
                .child(self.text[start..host.start].to_owned())
                .child(
                    div()
                        .min_w_0()
                        .font_family(fonts::MONO)
                        .text_size(px(13.))
                        .child(self.text[host.clone()].to_owned()),
                )
                .child(self.text[host.end..end].to_owned());
            line = line.child(item);
        }
        line
    }

    /// Its first words, semibold (they are none of its hosts).
    pub fn lead(mut self, lead: &'static str) -> Self {
        self.lead = lead;
        self
    }

    /// The sentence is about `short_name` too. One that fits a line
    /// moves to the next whole, never broken at its hyphens
    /// (`acme-vpn`): a word joiner after each.
    pub fn about(mut self, short_name: &str) -> Self {
        self.short_names.push(short_name.to_owned());
        // The longest first, so a name inside another is joined as part of
        // the longer one.
        let mut names = self.short_names.clone();
        names.sort_by_key(|n| std::cmp::Reverse(n.len()));
        self.text = self.text.replace('\u{2060}', "");
        for name in names.iter().filter(|n| crate::theme::fits_a_line(n)) {
            self.text = self
                .text
                .replace(name.as_str(), &name.replace('-', "-\u{2060}"));
        }
        self
    }

    /// Where the hosts, addresses and patterns are in the text (which may
    /// have `breakable`'s zero-width spaces in it), the short name among
    /// them.
    fn hosts(&self) -> Vec<Range<usize>> {
        let text = self.text.as_str();
        let mut found = Vec::new();
        for word in text.split_whitespace() {
            let start = word.as_ptr() as usize - text.as_ptr() as usize;
            let opened = word.trim_start_matches(['(', '\u{201c}']);
            let start = start + word.len() - opened.len();
            let ends = ['.', ',', ';', ':', '?', ')', '\u{201d}', '\u{2019}'];
            let host = opened.trim_end_matches(ends);
            // A name before its possessive: "acme-box\u{2019}s password".
            let host = host
                .strip_suffix("\u{2019}s")
                .map_or(host, |h| h.trim_end_matches(ends));
            let name = host.replace(['\u{200B}', '\u{2060}'], "");
            if is_host(&name) || self.short_names.contains(&name) {
                found.push(start..start + host.len());
            }
        }
        found
    }
}

impl RenderOnce for Said {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let style = window.text_style();
        let mut runs: Vec<TextRun> = Vec::new();
        let mut lead = style.to_run(self.lead.len());
        lead.font.weight = FontWeight::SEMIBOLD;
        runs.push(lead);
        let mut at = self.lead.len();
        for host in self.hosts() {
            runs.push(style.to_run(host.start - at));
            let mut run = style.to_run(host.len());
            run.font.family = fonts::MONO.into();
            runs.push(run);
            at = host.end;
        }
        runs.push(style.to_run(self.text.len() - at));
        runs.retain(|r| r.len > 0);
        StyledText::new(self.text).with_runs(runs)
    }
}

/// The sentences craked writes have the typewriter's mark between two
/// letters ("doesn't").
fn apostrophes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut prev = ' ';
    while let Some(c) = chars.next() {
        let inside = prev.is_alphabetic() && chars.peek().is_some_and(|n| n.is_alphabetic());
        out.push(if c == '\'' && inside { '\u{2019}' } else { c });
        prev = c;
    }
    out
}

/// A dotted name ("git.acme.internal") or pattern ("*.acme.internal",
/// "**.acme.internal", "*ppt*.acme.internal"), an address or a network;
/// never a number, a size or a version.
fn is_host(word: &str) -> bool {
    let (address, prefix) = word.split_once('/').unwrap_or((word, "0"));
    if address.parse::<std::net::IpAddr>().is_ok() {
        return prefix.parse::<u8>().is_ok();
    }
    let Some((_, last)) = word.rsplit_once('.') else {
        return false;
    };
    let fits = |l: &str| {
        !l.is_empty()
            && l.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_*".contains(c))
    };
    word.split('.').all(fits) && last.chars().any(char::is_alphabetic)
}

#[cfg(test)]
mod tests {
    fn found(text: &str) -> Vec<String> {
        let said = super::said(text);
        said.hosts()
            .into_iter()
            .map(|r| said.text[r].replace('\u{200B}', ""))
            .collect()
    }

    #[test]
    fn hosts_addresses_and_patterns_are_found_in_a_sentence() {
        let cases = [
            ("Sent git.acme.internal through ACME.", "git.acme.internal"),
            ("Left 10.62.0.77 alone.", "10.62.0.77"),
            ("Left 2001:db8::7 alone.", "2001:db8::7"),
            (
                "ACME IT allows learning for *.acme.internal",
                "*.acme.internal",
            ),
            ("Only 10.40.0.0/16.", "10.40.0.0/16"),
            ("Undid (jira.acme.internal).", "jira.acme.internal"),
            // practices-allow types: a test's sentence and the host found in it
            ("Ask git.acme.internal\u{2019}s owner.", "git.acme.internal"),
        ];
        for (text, host) in cases {
            assert_eq!(found(text), [host], "{text}");
        }
        assert_eq!(
            found("As expert.corp.acme.internal and expert.nordbank.internal. Until you choose"),
            ["expert.corp.acme.internal", "expert.nordbank.internal"]
        );
    }

    #[test]
    fn an_apostrophe_is_drawn_as_one() {
        let drawn = super::said("ACME's DNS doesn't know 'wiki'.").text;
        assert_eq!(drawn, "ACME\u{2019}s DNS doesn\u{2019}t know 'wiki'.");
    }

    #[test]
    fn a_short_name_is_a_host_where_the_sentence_is_about_it() {
        let said = super::said("ACME and Nordbank know expert.");
        assert!(said.hosts().is_empty());
        let about = said.about("expert");
        let at = about.hosts().pop().expect("the name is found");
        assert_eq!(&about.text[at], "expert");
        let other = super::said("An expertise.").about("expert");
        assert!(other.hosts().is_empty());
    }

    #[test]
    fn a_short_name_before_its_possessive_is_still_the_name() {
        let about = super::said("Asking for acme-box\u{2019}s password once.").about("acme-box");
        let at = about.hosts().pop().expect("the name is found");
        assert_eq!(&about.text[at], "acme-\u{2060}box");
    }

    #[test]
    fn a_sentence_may_be_about_several_short_names() {
        let about = super::said("Crake puts crake-link-acme-vpn beside acme-vpn.")
            .about("acme-vpn")
            .about("crake-link-acme-vpn");
        let mut found = about.hosts().into_iter().map(|at| &about.text[at]);
        assert_eq!(
            found.next(),
            Some("crake-\u{2060}link-\u{2060}acme-\u{2060}vpn")
        );
        assert_eq!(found.next(), Some("acme-\u{2060}vpn"));
        assert_eq!(found.next(), None);
    }

    #[test]
    fn numbers_versions_and_words_are_not_hosts() {
        for text in [
            "It answered in 38 ms. Refused directly.",
            "1.4 GB went direct. Crake 0.18.3 is out.",
            "Gone for 42 s. Its 5 hosts go through it again.",
            "Trying again\u{2026}",
        ] {
            assert!(found(text).is_empty(), "{text}: {:?}", found(text));
        }
    }
}
