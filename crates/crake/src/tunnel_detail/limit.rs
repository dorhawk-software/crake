//! Tunnel detail: what may go through a tunnel, above the hosts it let
//! through (design/proposals/what-may-go-through.html, 1, A; issue #37).
//! Until 2026-12-31 it stood at the window's end.

use super::*;

/// A list this long is shown whole; of a longer one, the first `SHOWN`.
const WHOLE: usize = 3;
const SHOWN: usize = 2;

/// Whose list limits a tunnel.
enum Whose {
    /// "Only what I list", in Edit.
    Yours,
    It,
}

/// A name or a network, as it's listed.
#[derive(Clone, Copy)]
struct Entry<'a>(&'a str);

/// A piece of a line that names entries: "a, b and 13 more".
#[derive(Debug, PartialEq, Eq)]
enum Part<'a> {
    Entry(&'a str),
    Joint(&'static str),
    More(usize),
}

impl std::fmt::Display for Part<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Entry(entry) => f.write_str(entry),
            Self::Joint(joint) => f.write_str(joint),
            Self::More(left) => write!(f, "{left} more"),
        }
    }
}

/// The list that limits `tunnel`, when it has one.
struct Limit<'a> {
    whose: Whose,
    entries: Vec<Entry<'a>>,
    /// What never goes through it, though it's listed ("Never send through
    /// Nordbank").
    except: Vec<Entry<'a>>,
}

impl<'a> Limit<'a> {
    fn of(tunnel: &'a Tunnel) -> Option<Self> {
        if tunnel.managed {
            return (!tunnel.learn.is_empty()).then(|| Self {
                whose: Whose::It,
                entries: tunnel.learn.iter().map(|entry| Entry(entry)).collect(),
                except: Vec::new(),
            });
        }
        let field = |name| tunnel.own.get(name).map_or("", String::as_str);
        // practices-allow types: New tunnel's word for the mode, as craked keeps it
        (field("mode") == "list").then(|| Self {
            whose: Whose::Yours,
            entries: field("list").lines().map(Entry).collect(),
            except: field("except").lines().map(Entry).collect(),
        })
    }
}

/// Whether what goes through `tunnel` is limited to a list.
pub(super) fn limited(tunnel: &Tunnel) -> bool {
    Limit::of(tunnel).is_some()
}

/// The limit, over the tabs; nothing for a tunnel without one.
pub(super) fn above_hosts(
    tunnel: &Tunnel,
    t: &Theme,
    cx: &mut Context<TunnelDetail>,
) -> Option<Div> {
    let limit = Limit::of(tunnel)?;
    let display = &tunnel.display;
    let line = div().flex().flex_wrap();
    let said = match limit.whose {
        Whose::It => {
            let line = named(words(line, &format!("{display} allows ")), &limit.entries);
            facts::who_decides(
                words(line, " Everything else stays direct."),
                String::new(),
                t,
            )
        }
        Whose::Yours => {
            let line = if limit.entries.is_empty() {
                words(line, &format!("Nothing is listed for {display} yet."))
            } else {
                let only = format!("Only these may go through {display}: ");
                named(words(line, &only), &limit.entries)
            };
            facts::who_decides(line, below_the_list(&limit.except), t).child(change_the_list(t, cx))
        }
    };
    Some(div().pb(px(20.)).child(said))
}

/// What the list doesn't say itself: what's left out, and that adding by
/// hand goes past it.
fn below_the_list(except: &[Entry]) -> String {
    let rest = "Anything else stays direct, unless you add it below.";
    if except.is_empty() {
        return rest.to_owned();
    }
    let never_text: String = counted(except).iter().map(ToString::to_string).collect();
    format!("Never {never_text}. {rest}")
}

fn change_the_list(t: &Theme, cx: &mut Context<TunnelDetail>) -> impl IntoElement {
    crate::controls::action("change-list", "Change the list\u{2026}", t)
        .flex_none()
        .keys()
        .on_click(cx.listener(|this, _, _, _| this.ask(Request::ChangeList(this.tunnel.clone()))))
        .test_support()
}

/// Words that wrap as one part of the line.
// practices-allow types: any words of the line
fn words(line: Div, wording: &str) -> Div {
    line.child(wording.replace(' ', "\u{a0}"))
}

/// The entries in mono, what's between them in the text's own face.
fn named(line: Div, entries: &[Entry]) -> Div {
    let named = counted(entries).into_iter().fold(line, |line, part| {
        let text = div().child(part.to_string().replace(' ', "\u{a0}"));
        line.child(match part {
            Part::Entry(_) => text.font_family(fonts::MONO).text_size(px(13.)),
            Part::Joint(_) | Part::More(_) => text,
        })
    });
    named.child(".")
}

/// "a and b"; of a long list "a, b and 13 more".
fn counted<'a>(entries: &[Entry<'a>]) -> Vec<Part<'a>> {
    let shown = if entries.len() > WHOLE {
        SHOWN
    } else {
        entries.len()
    };
    let named = entries[..shown].iter().map(|entry| Part::Entry(entry.0));
    let more = (shown < entries.len()).then(|| Part::More(entries.len() - shown));
    let parts: Vec<Part> = named.chain(more).collect();
    let last = parts.len() - 1;
    let joined = parts.into_iter().enumerate().flat_map(|(i, part)| {
        let joint = if i == last { " and " } else { ", " };
        (i > 0)
            .then_some(Part::Joint(joint))
            .into_iter()
            .chain([part])
    });
    joined.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_list_is_counted() {
        let said = |list_text: &'static str| -> String {
            let entries: Vec<Entry> = list_text.split(' ').map(Entry).collect();
            counted(&entries).iter().map(ToString::to_string).collect()
        };
        assert_eq!(said("a"), "a");
        assert_eq!(said("a b c"), "a, b and c");
        assert_eq!(said("a b c d"), "a, b and 2 more");
    }

    #[test]
    fn what_never_goes_through_is_said_first() {
        assert_eq!(
            below_the_list(&[Entry("status.nordbank.example")]),
            "Never status.nordbank.example. Anything else stays direct, unless you add it below."
        );
    }
}
