//! When a notification says a version, and in which words.

use std::collections::BTreeSet;
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

use super::How;

/// The reminder comes a week after the version was found.
pub const REMIND_AFTER: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// A Crake version, as its release names it ("0.21.0").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version(pub String);

/// What notifications said of the newest version: when it was found, and
/// whether the week's reminder went.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Told {
    pub version: Version,
    pub found_at: SystemTime,
    pub reminded: bool,
}

/// Which notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tell {
    /// The daily check found it.
    Found,
    /// A week later, still not installed: the last one.
    LastReminder,
}

/// Whether anything may be said of `newest`: newer than this Crake, not
/// "Not now"'d, and "Tell me when there's a new version" on (E).
pub fn may_tell(newest: &Version, switch_on: bool, dismissed: &BTreeSet<String>) -> bool {
    switch_on
        && crate::versions::newer(&newest.0, crate::versions::this())
        && !dismissed.contains(&crate::versions::dismiss_key(&newest.0))
}

/// A notification to show, and what's remembered once it's shown.
#[derive(Debug, PartialEq, Eq)]
pub struct Next {
    pub tell: Tell,
    pub told: Told,
}

/// What to tell of `newest` at `now`, after `told`: a version not told
/// yet is found; the same one again only for its reminder, a week on,
/// once.
pub fn next(told: Option<&Told>, newest: &Version, now: SystemTime) -> Option<Next> {
    match told {
        Some(t) if t.version == *newest => {
            let due = now
                .duration_since(t.found_at)
                .is_ok_and(|gone| gone >= REMIND_AFTER);
            (due && !t.reminded).then(|| Next {
                tell: Tell::LastReminder,
                told: Told {
                    reminded: true,
                    ..t.clone()
                },
            })
        }
        _ => Some(Next {
            tell: Tell::Found,
            told: Told {
                version: newest.clone(),
                found_at: now,
                reminded: false,
            },
        }),
    }
}

/// A notification's words.
#[derive(Debug, PartialEq, Eq)]
pub struct Words {
    pub title: String,
    pub body: String,
}

/// What the notification says (the proposal's sentences).
// practices-allow types: the version this Crake is, as versions::this gives it
pub fn words(tell: Tell, newest: &Version, have: &str, how: How) -> Words {
    let then = match (tell, how) {
        (Tell::LastReminder, _) => {
            "Crake said so a week ago; this is the last reminder, then only its panel says so."
        }
        (Tell::Found, How::Installs) => {
            "Crake downloads it, checks that it arrived whole and opens its installer."
        }
        (Tell::Found, How::Page) => "Its page has the package for this computer.",
        (Tell::Found, How::Panel) => {
            "Its notice in Crake\u{2019}s panel downloads and installs it."
        }
    };
    Words {
        title: format!("Crake {} is out", newest.0),
        body: format!("You have {have}. {then}"),
    }
}

/// G's notification: downloaded and checked.
pub fn ready(newest: &Version) -> Words {
    Words {
        title: format!("Crake {} is ready to install", newest.0),
        body: "It arrived whole. Installing quits Crake for a moment.".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version(s.into())
    }

    fn day(n: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(n * 24 * 60 * 60)
    }

    #[test]
    fn found_once_then_reminded_a_week_later_then_never() {
        let found = next(None, &v("99.1.0"), day(1)).unwrap();
        assert_eq!(found.tell, Tell::Found);
        assert_eq!(next(Some(&found.told), &v("99.1.0"), day(7)), None);
        let again = next(Some(&found.told), &v("99.1.0"), day(8)).unwrap();
        assert_eq!(again.tell, Tell::LastReminder);
        assert_eq!(again.told.found_at, day(1), "found when it was");
        assert_eq!(next(Some(&again.told), &v("99.1.0"), day(30)), None);
        // The next version is found anew.
        let newer = next(Some(&again.told), &v("99.2.0"), day(31)).unwrap();
        assert_eq!(newer.tell, Tell::Found);
        assert!(!newer.told.reminded);
    }

    #[test]
    fn nothing_is_said_switched_off_not_now_d_or_not_newer() {
        let none = BTreeSet::new();
        assert!(may_tell(&v("99.1.0"), true, &none));
        assert!(!may_tell(&v("99.1.0"), false, &none), "E: the switch alone");
        let not_now = [crate::versions::dismiss_key("99.1.0")].into();
        assert!(!may_tell(&v("99.1.0"), true, &not_now));
        assert!(may_tell(&v("99.2.0"), true, &not_now), "per version");
        assert!(!may_tell(&v(crate::versions::this()), true, &none));
    }

    #[test]
    fn each_system_says_what_its_button_does() {
        let new = v("0.21.0");
        let said = |tell, how| words(tell, &new, "0.20.2", how);
        assert_eq!(
            said(Tell::Found, How::Installs),
            Words {
                title: "Crake 0.21.0 is out".into(),
                body: "You have 0.20.2. Crake downloads it, checks that it arrived whole and \
                       opens its installer."
                    .into(),
            }
        );
        assert_eq!(
            said(Tell::Found, How::Page).body,
            "You have 0.20.2. Its page has the package for this computer."
        );
        assert_eq!(
            said(Tell::Found, How::Panel).body,
            "You have 0.20.2. Its notice in Crake\u{2019}s panel downloads and installs it."
        );
        assert_eq!(
            ready(&new),
            Words {
                title: "Crake 0.21.0 is ready to install".into(),
                body: "It arrived whole. Installing quits Crake for a moment.".into(),
            }
        );
        assert_eq!(
            said(Tell::LastReminder, How::Installs).body,
            "You have 0.20.2. Crake said so a week ago; this is the last reminder, then only its \
             panel says so."
        );
    }
}
