//! Where a new version is, once "Download and install" was pressed, and
//! what the panel's notice says of it (the proposal's sentences, C and G).

use std::path::PathBuf;

use super::{How, Version};

/// A size in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Bytes(pub u64);

/// A megabyte, as the notice counts them (the proposal's "38 MB").
const MB: u64 = 1_000_000;

impl Bytes {
    /// Whole megabytes: what came is never rounded up.
    const fn came(self) -> u64 {
        self.0 / MB
    }

    /// The file's size, to the nearest megabyte.
    const fn size(self) -> u64 {
        (self.0 + MB / 2) / MB
    }
}

/// How far a download got: what came, of the whole (known once the
/// server said).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Got {
    pub came: Bytes,
    pub of: Option<Bytes>,
}

impl Got {
    fn words(self) -> Option<String> {
        let of = self.of?;
        Some(format!("{} of {} MB", self.came.came(), of.size()))
    }
}

/// A step after "Download and install".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Downloading(Version, Got),
    /// The connection dropped.
    DidntDownload(Version, Got),
    /// What came isn't the file SHA256SUMS lists: deleted.
    NotWhole(Version),
    /// Downloaded and checked: the installer waits for Install now (G).
    Ready(Version, PathBuf),
    /// The installer is open; when it closes without installing, Ready
    /// again.
    Open(Version, PathBuf),
}

impl Step {
    pub const fn version(&self) -> &Version {
        match self {
            Self::Downloading(v, _)
            | Self::DidntDownload(v, _)
            | Self::NotWhole(v)
            | Self::Ready(v, _)
            | Self::Open(v, _) => v,
        }
    }
}

/// What can be pressed on the notice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Press {
    DownloadAndInstall,
    /// Linux: the version's page has its package.
    OpenItsPage,
    StopDownloading,
    TryAgain,
    InstallNow,
    NotNow,
}

impl Press {
    pub const fn label(&self) -> &'static str {
        match self {
            Self::DownloadAndInstall => "Download and install",
            Self::OpenItsPage => "Open its page",
            Self::StopDownloading => "Stop downloading",
            Self::TryAgain => "Try again",
            Self::InstallNow => "Install now",
            Self::NotNow => "Not now",
        }
    }
}

/// The bird before the notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bird {
    Still,
    /// Dashed, its dashes going round: work under way.
    Working,
    /// Trouble's red badge: it didn't come, or not whole.
    Trouble,
}

/// The notice: its title, the line under it, its buttons and its bird.
#[derive(Debug, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub body: String,
    pub presses: Vec<Press>,
    pub bird: Bird,
}

/// What stops "Install now" for a while: a tunnel connecting or signing
/// in, by the name the person gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waits(pub String);

/// The notice for a version that is out, nothing pressed yet.
// practices-allow types: the version this Crake is, as versions::this gives it
pub fn out(new: &Version, have: &str, how: How) -> Notice {
    let (then, act) = match how {
        How::Page => (
            "Its page has the package for this computer.",
            Press::OpenItsPage,
        ),
        How::Installs | How::Panel => (
            "Crake downloads it, checks that it arrived whole and opens its installer.",
            Press::DownloadAndInstall,
        ),
    };
    Notice {
        title: format!("Crake {} is out.", new.0),
        body: format!("You have {have}. {then}"),
        presses: vec![act, Press::NotNow],
        bird: Bird::Still,
    }
}

/// The notice for a step; `waits` while a tunnel connects or signs in.
pub fn notice(step: &Step, waits: Option<&Waits>) -> Notice {
    let v = &step.version().0;
    match step {
        Step::Downloading(_, got) => Notice {
            title: format!("Downloading Crake {v}\u{2026}"),
            body: match got.words() {
                Some(far) => format!("{far}. Then Crake checks that it arrived whole."),
                None => "Then Crake checks that it arrived whole.".to_owned(),
            },
            presses: vec![Press::StopDownloading],
            bird: Bird::Working,
        },
        Step::DidntDownload(_, got) => didnt_download(v, *got),
        Step::NotWhole(_) => Notice {
            title: format!("Crake {v} didn\u{2019}t arrive whole."),
            body: format!(
                "What came isn\u{2019}t the file listed for {v}, so Crake deleted it. Nothing was \
                 installed."
            ),
            presses: vec![Press::TryAgain, Press::NotNow],
            bird: Bird::Trouble,
        },
        Step::Ready(..) => ready(v, waits),
        Step::Open(..) => Notice {
            title: "The installer is open.".to_owned(),
            body: OPEN.to_owned(),
            presses: vec![],
            bird: Bird::Still,
        },
    }
}

fn didnt_download(v: &str, got: Got) -> Notice {
    Notice {
        title: format!("Crake {v} didn\u{2019}t download."),
        body: match got.words() {
            Some(far) => format!("The connection dropped at {far}. Nothing was installed."),
            None => "The connection dropped. Nothing was installed.".to_owned(),
        },
        presses: vec![Press::TryAgain, Press::NotNow],
        bird: Bird::Trouble,
    }
}

/// G: Install now waits while a tunnel connects or signs in.
fn ready(v: &str, waits: Option<&Waits>) -> Notice {
    let title = format!("Crake {v} is ready to install.");
    match waits {
        Some(Waits(tunnel)) => Notice { title, body: format!("It waits until {tunnel} has connected: installing now would interrupt that."), presses: vec![Press::NotNow], bird: Bird::Still, },
        None => Notice { title, body: "It arrived whole. Installing quits Crake for a moment; your tunnels reconnect with \
             your sign-ins."
                .to_owned(), presses: vec![Press::InstallNow, Press::NotNow], bird: Bird::Still, },
    }
}

/// While the installer is open: what the system asks, then what happens.
const OPEN: &str = if cfg!(windows) {
    "Windows asks whether to let it make changes, then the installer closes this Crake and \
     starts the new one. Your tunnels reconnect with your sign-ins."
} else {
    "It asks for your password, then starts the new Crake. Your tunnels reconnect with your \
     sign-ins."
};

#[cfg(test)]
mod tests {
    use super::*;

    fn v() -> Version {
        Version("0.21.0".into())
    }

    const GOT: Got = Got {
        came: Bytes(14_600_000),
        of: Some(Bytes(37_800_000)),
    };

    #[test]
    fn out_offers_what_this_computer_can_do() {
        let mac = out(&v(), "0.20.2", How::Panel);
        assert_eq!(mac.title, "Crake 0.21.0 is out.");
        assert_eq!(
            mac.body,
            "You have 0.20.2. Crake downloads it, checks that it arrived whole and opens its \
             installer."
        );
        assert_eq!(mac.presses, [Press::DownloadAndInstall, Press::NotNow]);
        assert_eq!(out(&v(), "0.20.2", How::Installs), mac, "Windows the same");
        let linux = out(&v(), "0.20.2", How::Page);
        assert_eq!(linux.presses, [Press::OpenItsPage, Press::NotNow]);
        assert_eq!(
            linux.body,
            "You have 0.20.2. Its page has the package for this computer."
        );
    }

    #[test]
    fn a_download_counts_whole_megabytes_of_its_size() {
        let n = notice(&Step::Downloading(v(), GOT), None);
        assert_eq!(n.title, "Downloading Crake 0.21.0\u{2026}");
        assert_eq!(
            n.body,
            "14 of 38 MB. Then Crake checks that it arrived whole."
        );
        assert_eq!(n.presses, [Press::StopDownloading]);
        assert_eq!(n.bird, Bird::Working);
        let no_size = Got { of: None, ..GOT };
        assert_eq!(
            notice(&Step::Downloading(v(), no_size), None).body,
            "Then Crake checks that it arrived whole."
        );
    }

    #[test]
    fn what_failed_says_how_far_it_got_and_that_nothing_was_installed() {
        let n = notice(&Step::DidntDownload(v(), GOT), None);
        assert_eq!(n.title, "Crake 0.21.0 didn\u{2019}t download.");
        assert_eq!(
            n.body,
            "The connection dropped at 14 of 38 MB. Nothing was installed."
        );
        assert_eq!(n.presses, [Press::TryAgain, Press::NotNow]);
        assert_eq!(n.bird, Bird::Trouble);
        let n = notice(&Step::NotWhole(v()), None);
        assert_eq!(n.title, "Crake 0.21.0 didn\u{2019}t arrive whole.");
        assert_eq!(
            n.body,
            "What came isn\u{2019}t the file listed for 0.21.0, so Crake deleted it. Nothing was \
             installed."
        );
        assert_eq!(n.bird, Bird::Trouble);
    }

    #[test]
    fn install_now_waits_while_a_tunnel_connects() {
        let ready = Step::Ready(v(), PathBuf::from("Crake-0.21.0.pkg"));
        let n = notice(&ready, None);
        assert_eq!(n.title, "Crake 0.21.0 is ready to install.");
        assert_eq!(n.presses, [Press::InstallNow, Press::NotNow]);
        let n = notice(&ready, Some(&Waits("ACME".into())));
        assert_eq!(
            n.body,
            "It waits until ACME has connected: installing now would interrupt that."
        );
        assert_eq!(n.presses, [Press::NotNow], "only the way out");
        let open = notice(&Step::Open(v(), PathBuf::new()), None);
        assert_eq!(open.title, "The installer is open.");
        assert!(open.presses.is_empty());
    }
}
