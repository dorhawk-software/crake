//! A quiet notification per host Crake routed on its own
//! (design/DESIGN.md, Platform notes). Decisions you made yourself aren't
//! announced back to you. Settings choose: nothing, a quiet notification, or
//! one with the bird's call ("crex crex").

use crake_proto::{LogEntry, LogKind};
use notify_rust::Notification;
#[cfg(not(target_os = "macos"))]
use notify_rust::{NotificationResponse, Timeout, Urgency};

use crate::Request;
use crate::prefs::Notify;

// macOS: Crake shows plain notifications there (no urgency; no actions,
// though notify-rust 4.19 has them: one shows as a button, several as an
// "Options" menu; not tried on a Mac yet, docs/engineering/not-now.md);
// the panel offers what the buttons would.
#[cfg(target_os = "macos")]
pub use plain::{
    also_answered, asked, left_running, new_version, no_tray, ready_to_install, routed, short_name,
    stopped,
};

/// The desktop entry and icon name the packages install
/// (`software.dorhawk.crake.desktop`, the hicolor theme's
/// `software.dorhawk.crake`).
const APP_ID: &str = "software.dorhawk.crake";

/// Crake.app's bundle identifier (packaging/macos/Info.plist).
#[cfg(target_os = "macos")]
const BUNDLE_ID: &str = "software.dorhawk.Crake";

/// What every notification starts from: Crake's name and the bird, and,
/// on Linux, its desktop entry, so the desktop shows them as Crake's
/// (GNOME showed a generic glyph and no icon without them, 2026-10-19).
fn crakes() -> Notification {
    // macOS: notifications are Crake.app's. Unless told, notify-rust's
    // macOS part asks AppleScript for an app named "use_default", and macOS
    // opened its "Where is use_default?" chooser in front of the user
    // (2026-10-26).
    #[cfg(target_os = "macos")]
    {
        static SET: std::sync::Once = std::sync::Once::new();
        SET.call_once(|| {
            let _ = notify_rust::set_application(BUNDLE_ID);
        });
    }
    let mut n = Notification::new();
    n.appname("Crake").icon(APP_ID);
    #[cfg(target_os = "linux")]
    n.hint(notify_rust::Hint::DesktopEntry(APP_ID.into()));
    // Windows: Crake's registered ID, so they're Crake's, not PowerShell's.
    #[cfg(windows)]
    if let Some(crate::sys::app_id::AppId(id)) = crate::sys::app_id::here() {
        n.app_id(id);
    }
    n
}

/// A sentence with nothing to do about it, the same on every system: a
/// report that finished saving after Settings, which would have said so,
/// was closed. Never from a test.
pub fn said(summary: &str, body: &str) {
    if cfg!(test) {
        return;
    }
    let mut n = crakes();
    n.summary(summary).body(body);
    std::thread::spawn(move || {
        let _ = n.show();
    });
}

/// A notification a log entry is worth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Telling {
    Routed,
    /// A tunnel stopped by itself, or its sign-in ran out: why, and an
    /// offer to switch it back on.
    Stopped,
    /// An OpenVPN 3 process left running: it needs the user (sudo).
    LeftRunning,
    /// A short name a tunnel knows: which tunnel's full name it means.
    ShortName,
    /// "Ask me first": the user decides.
    Asked,
    /// "When two tunnels answer: Ask me".
    AlsoAnswered,
}

impl Telling {
    /// All a discreet alert says of it.
    fn discreet_title(self) -> &'static str {
        match self {
            Self::Routed | Self::AlsoAnswered => "Crake changed a route.",
            _ => "Crake needs your attention.",
        }
    }

    /// The call goes with a host routed and with a question.
    pub fn calls(self) -> bool {
        matches!(self, Self::Routed | Self::ShortName | Self::Asked)
    }
}

/// No name, address or tunnel, for a lock screen: it isn't even handed the
/// entry ("Hide names in notifications").
pub fn discreet(telling: Telling, requests: async_channel::Sender<Request>) {
    let mut n = crakes();
    n.summary(telling.discreet_title())
        .body("Open the tray for details.");
    #[cfg(not(target_os = "macos"))]
    {
        let shown = match telling {
            Telling::Routed => ROUTED_SHOWN,
            Telling::AlsoAnswered => ALSO_ANSWERED_SHOWN,
            Telling::Asked | Telling::ShortName => ASKED_SHOWN,
            Telling::Stopped | Telling::LeftRunning => STOPPED_SHOWN,
        };
        n.timeout(Timeout::Milliseconds(shown))
            .action("default", "Open Crake");
    }
    std::thread::spawn(move || shown(&n, &requests));
}

/// Show it; a click on it opens the panel.
#[cfg(not(target_os = "macos"))]
fn shown(n: &Notification, requests: &async_channel::Sender<Request>) {
    let Ok(handle) = n.show() else { return };
    let _ = handle.wait_for_response(|answer: &NotificationResponse| {
        if matches!(answer, NotificationResponse::Default) {
            requests.send_blocking(Request::Panel(None)).ok();
        }
    });
}

/// macOS: plain, as Crake's others there.
#[cfg(target_os = "macos")]
fn shown(n: &Notification, _requests: &async_channel::Sender<Request>) {
    let _ = n.show();
}

/// What to notify of `entry`, as Settings' "When Crake routes a host" says
/// (`how`). "Say nothing" is nothing at all, questions too: the panel
/// keeps them, with their buttons.
pub fn tellings(entry: &LogEntry, how: Notify) -> impl Iterator<Item = Telling> {
    let asked = entry.kind == LogKind::Asked;
    let stopped = entry.is_unexpected_stop() || entry.is_sign_in_needed();
    let all = [
        (worth_telling(entry), Telling::Routed),
        (stopped, Telling::Stopped),
        (entry.is_left_running(), Telling::LeftRunning),
        (asked && entry.short.is_some(), Telling::ShortName),
        (asked && entry.short.is_none(), Telling::Asked),
        (!entry.others.is_empty(), Telling::AlsoAnswered),
    ];
    all.into_iter()
        .filter(move |_| how != Notify::Nothing)
        .filter_map(|(is, telling)| is.then_some(telling))
}

/// Crake decided it, not you.
fn worth_telling(entry: &LogEntry) -> bool {
    entry.kind == LogKind::Routed
        && !entry.hosts.is_empty()
        && !entry.reason.as_deref().unwrap_or("").starts_with("You ")
}

/// How long each notification stays, in ms: a routed host (quiet, brief),
/// another tunnel answering too, a host waiting for your decision.
#[cfg(not(target_os = "macos"))]
const ROUTED_SHOWN: u32 = 8000;
#[cfg(not(target_os = "macos"))]
const ALSO_ANSWERED_SHOWN: u32 = 15_000;
#[cfg(not(target_os = "macos"))]
const ASKED_SHOWN: u32 = 20_000;
/// A tunnel that stopped by itself: until dismissed (it may need you).
#[cfg(not(target_os = "macos"))]
const STOPPED_SHOWN: u32 = 0;

/// What every notification starts from: the entry's message and reason.
#[cfg(not(target_os = "macos"))]
fn note(entry: &LogEntry, urgency: Urgency, timeout_ms: u32) -> Notification {
    let mut n = crakes();
    n.summary(&entry.message)
        .body(entry.reason.as_deref().unwrap_or(""))
        .urgency(urgency)
        .timeout(Timeout::Milliseconds(timeout_ms));
    // The desktop's notification category (freedesktop only).
    #[cfg(target_os = "linux")]
    n.hint(notify_rust::Hint::Category("network".into()));
    n
}

fn route_body(entry: &LogEntry) -> String {
    let paused = "Moving hosts, Undo and Redo are temporarily unavailable.";
    // With other tunnels, the reason offers a move.
    let reason = entry.reason.iter().filter(|_| entry.others.is_empty());
    reason.fold(paused.to_owned(), |said, reason| {
        format!("{said}\n{reason}")
    })
}

#[cfg(not(target_os = "macos"))]
pub fn routed(entry: &LogEntry, requests: async_channel::Sender<Request>) {
    // Normal, not Low: GNOME shows a Low notification only in the list
    // under the clock, with no banner, so "Quiet notification" showed
    // nothing on screen there (gnome-shell's messageTray; decided with the
    // user, 2026-10-29). GNOME keeps its own 4 s, not ROUTED_SHOWN.
    let mut n = note(entry, Urgency::Normal, ROUTED_SHOWN);
    n.body(&route_body(entry)).action("default", "Open Crake");
    std::thread::spawn(move || {
        let Ok(handle) = n.show() else { return };
        let answer = |answer: &NotificationResponse| {
            if matches!(answer, NotificationResponse::Default) {
                requests.send_blocking(Request::Panel(None)).ok();
            }
        };
        let _ = handle.wait_for_response(answer);
    });
}

/// Another tunnel answered for a host too ("When two tunnels answer: Ask
/// me"): keep the current route.
#[cfg(not(target_os = "macos"))]
pub fn also_answered(entry: &LogEntry, keep_label: &str) {
    let mut n = note(entry, Urgency::Normal, ALSO_ANSWERED_SHOWN);
    n.body(&route_body(entry)).action("keep", keep_label);
    std::thread::spawn(move || {
        // Keeping the route changes nothing: there's no answer to wait for.
        let _ = n.show();
    });
}

/// "Keep ACME": the answer that changes nothing names the tunnel kept, as
/// the panel's does.
pub fn keep_label(entry: &LogEntry, model: &crate::model::Model) -> String {
    format!("Keep {}", model.display_of(entry.tunnel.as_deref()))
}

/// "Ask me first": a host needs the tunnel; send it through, or leave it.
#[cfg(not(target_os = "macos"))]
pub fn asked(entry: &LogEntry, display: String, requests: async_channel::Sender<Request>) {
    let (Some(tunnel), hosts) = (entry.tunnel.clone(), entry.hosts.clone()) else {
        return;
    };
    let mut n = note(entry, Urgency::Normal, ASKED_SHOWN);
    n.action("send", &format!("Send through {display}"))
        .action("leave", "Leave it");
    let leave = format!("leave:{}", entry.ts);
    std::thread::spawn(move || {
        let Ok(handle) = n.show() else { return };
        handle.wait_for_action(|action| {
            if action == "send" {
                requests.send_blocking(Request::Send(tunnel, hosts)).ok();
            } else if matches!(action, "leave") {
                requests.send_blocking(Request::Dismiss(leave.clone())).ok();
            }
        });
    });
}

pub(crate) fn short_title(short_name: &str, choices: usize) -> String {
    if choices == 1 {
        return format!("Use {short_name} as a short name?");
    }
    format!("Which {short_name} do you mean?")
}

/// A short name a tunnel's DNS knows ("ACME knows expert as …"): use
/// that tunnel's full name for it, one button per tunnel that knows it.
/// `displays`: each tunnel's display name, in the entry's order.
#[cfg(not(target_os = "macos"))]
pub fn short_name(
    entry: &LogEntry,
    displays: Vec<String>,
    requests: async_channel::Sender<Request>,
) {
    let Some(short) = entry.short.clone() else {
        return;
    };
    let mut n = note(entry, Urgency::Normal, ASKED_SHOWN);
    n.summary(&short_title(&short.name, displays.len()))
        .body("Choose a company to open the site.");
    for (i, display) in displays.iter().enumerate() {
        n.action(
            &i.to_string(),
            &format!("Use {}", crate::model::waiting::possessive(display)),
        );
    }
    n.action("leave", "Not now");
    let later = crate::model::waiting::key(entry);
    std::thread::spawn(move || {
        let Ok(handle) = n.show() else { return };
        handle.wait_for_action(|action| {
            if matches!(action, "leave") {
                requests.send_blocking(Request::Dismiss(later.clone())).ok();
                return;
            }
            let chosen = action.parse::<usize>().ok();
            if let Some((tunnel, full)) = chosen.and_then(|i| short.full.get(i)).cloned() {
                requests
                    .send_blocking(Request::UseShortName(tunnel, short.name.clone(), full))
                    .ok();
            }
        });
    });
}

/// A newer Crake (`update`): what Crake does with it, and Not now, which
/// stops it for that version (the panel's notice too). Stays until
/// dismissed. On Windows "Download and install" opens the panel at its
/// notice (C); on Linux "Open its page" opens the release's page.
#[cfg(not(target_os = "macos"))]
pub fn new_version(
    newest: &crate::update::Version,
    tell: crate::update::Tell,
    requests: async_channel::Sender<Request>,
) {
    use crate::update::{Act, How, Version};
    let how = How::here();
    let words = crate::update::told::words(tell, newest, crate::versions::this(), how);
    let mut n = crakes();
    n.summary(&words.title)
        .body(&words.body)
        .urgency(Urgency::Normal)
        .timeout(Timeout::Milliseconds(STOPPED_SHOWN));
    match how {
        How::Installs => n.action("install", "Download and install"),
        _ => n.action("page", "Open its page"),
    };
    n.action("not-now", "Not now")
        .action("default", "Open Crake");
    let version = newest.0.clone();
    std::thread::spawn(move || {
        let Ok(handle) = n.show() else { return };
        handle.wait_for_action(|action| {
            let request = match action {
                // practices-allow types: notify-rust's key for the button, as it reports it
                "install" => Request::Update(Act::Download(Version(version.clone()))),
                // practices-allow types: notify-rust's key for the button, as it reports it
                "default" => Request::Panel(None),
                // practices-allow types: notify-rust's key for the button, as it reports it
                "page" => Request::OpenUrl(crate::versions::download(&version)),
                // practices-allow types: notify-rust's key for the button, as it reports it
                "not-now" => Request::Dismiss(crate::versions::dismiss_key(&version)),
                _ => return,
            };
            requests.send_blocking(request).ok();
        });
    });
}

/// The new version downloaded and checked (G): Install now, or Not now.
#[cfg(not(target_os = "macos"))]
pub fn ready_to_install(newest: &crate::update::Version, requests: async_channel::Sender<Request>) {
    use crate::update::Act;
    let words = crate::update::told::ready(newest);
    let mut n = crakes();
    n.summary(&words.title)
        .body(&words.body)
        .urgency(Urgency::Normal)
        .timeout(Timeout::Milliseconds(STOPPED_SHOWN))
        .action("install", "Install now")
        .action("not-now", "Not now")
        .action("default", "Open Crake");
    let version = newest.clone();
    std::thread::spawn(move || {
        let Ok(handle) = n.show() else { return };
        handle.wait_for_action(|action| {
            let request = match action {
                // practices-allow types: notify-rust's key for the button, as it reports it
                "install" => Request::Update(Act::InstallNow),
                // practices-allow types: notify-rust's key for the button, as it reports it
                "not-now" => Request::Update(Act::NotNow(version.clone())),
                // practices-allow types: notify-rust's key for the button, as it reports it
                "default" => Request::Panel(None),
                _ => return,
            };
            requests.send_blocking(request).ok();
        });
    });
}

/// A tunnel stopped without being asked to (`LogEntry::is_unexpected_stop`):
/// say why, and offer to switch it back on (sign-in opens if it needs one).
#[cfg(not(target_os = "macos"))]
pub fn stopped(entry: &LogEntry, requests: async_channel::Sender<Request>) {
    let Some(tunnel) = entry.tunnel.clone() else {
        return;
    };
    let mut n = note(entry, Urgency::Normal, STOPPED_SHOWN);
    n.action(
        "on",
        if entry.is_sign_in_needed() {
            "Sign in"
        } else {
            "Switch on"
        },
    )
    .action("default", "Open Crake");
    std::thread::spawn(move || {
        let Ok(handle) = n.show() else { return };
        handle.wait_for_action(|action| match action {
            "on" => {
                requests.send_blocking(Request::Switch(tunnel, true)).ok();
            }
            "default" => {
                requests.send_blocking(Request::Panel(None)).ok();
            }
            _ => {}
        });
    });
}

/// An OpenVPN 3 process left running (`LogEntry::is_left_running`): stays
/// until dismissed, since only the user can stop it (the reason has how).
#[cfg(not(target_os = "macos"))]
pub fn left_running(entry: &LogEntry) {
    let n = note(entry, Urgency::Normal, STOPPED_SHOWN);
    std::thread::spawn(move || {
        let _ = n.show();
    });
}

/// Nothing shows tray icons (`no_tray`), told once at login: what would
/// bring the bird back, with the button that does it when Crake can.
#[cfg(not(target_os = "macos"))]
pub fn no_tray(remedy: &crate::no_tray::Remedy, requests: async_channel::Sender<Request>) {
    let mut n = crakes();
    n.summary(crate::no_tray::NOTIFICATION_TITLE)
        .body(remedy.notification())
        .urgency(Urgency::Normal)
        .timeout(Timeout::Milliseconds(STOPPED_SHOWN));
    let switch = match remedy {
        crate::no_tray::Remedy::SwitchOn(id) => Some(id.clone()),
        _ => None,
    };
    if switch.is_some() {
        n.action("switch", crate::no_tray::SWITCH_ON);
    }
    n.action("default", "Open Crake");
    std::thread::spawn(move || {
        let Ok(handle) = n.show() else { return };
        handle.wait_for_action(|action| {
            let request = match (action, &switch) {
                ("switch", Some(id)) => {
                    Request::NoTray(crate::tray_host::Event::SwitchOn(id.clone()))
                }
                ("default", _) => Request::Panel(None),
                _ => return,
            };
            requests.send_blocking(request).ok();
        });
    });
}

#[cfg(target_os = "macos")]
mod plain {
    use super::{LogEntry, Request, crakes};

    fn show(entry: &LogEntry) {
        let mut n = crakes();
        n.summary(&entry.message)
            .body(entry.reason.as_deref().unwrap_or(""));
        std::thread::spawn(move || {
            let _ = n.show();
        });
    }

    pub fn routed(entry: &LogEntry, _requests: async_channel::Sender<Request>) {
        super::said(&entry.message, &super::route_body(entry));
    }

    pub fn also_answered(entry: &LogEntry, _keep_label: &str) {
        super::said(&entry.message, &super::route_body(entry));
    }

    pub fn asked(entry: &LogEntry, _display: String, _requests: async_channel::Sender<Request>) {
        show(entry);
    }

    /// The panel's notice offers "Use ACME's". The title only: a
    /// notification shows on the lock screen, and the reason names each
    /// company's full name for it (waiting-for-you.html).
    pub fn short_name(
        entry: &LogEntry,
        _displays: Vec<String>,
        _requests: async_channel::Sender<Request>,
    ) {
        let mut n = crakes();
        let short = entry.short.as_ref().expect("a short name notification");
        n.summary(&super::short_title(&short.name, _displays.len()))
            .body("Choose in the tray.");
        std::thread::spawn(move || {
            let _ = n.show();
        });
    }

    pub fn stopped(entry: &LogEntry, _requests: async_channel::Sender<Request>) {
        show(entry);
    }

    pub fn left_running(entry: &LogEntry) {
        show(entry);
    }

    /// macOS always has its menu bar, so this isn't expected there; plain
    /// like the rest, should it come.
    /// A click on a version's notification: the panel opens at its
    /// notice (A).
    fn opens_the_panel(n: notify_rust::Notification, requests: async_channel::Sender<Request>) {
        std::thread::spawn(move || {
            let Ok(handle) = n.show() else { return };
            handle.wait_for_action(|action| {
                // practices-allow types: notify-rust's key for a click on the notification itself
                if action == "default" {
                    requests.send_blocking(Request::Panel(None)).ok();
                }
            });
        });
    }

    /// A newer Crake, in words only (A): its notice in the panel does
    /// the rest.
    pub fn new_version(
        newest: &crate::update::Version,
        tell: crate::update::Tell,
        requests: async_channel::Sender<Request>,
    ) {
        let words = crate::update::told::words(
            tell,
            newest,
            crate::versions::this(),
            crate::update::How::here(),
        );
        let mut n = crakes();
        n.summary(&words.title).body(&words.body);
        opens_the_panel(n, requests);
    }

    /// Downloaded and checked, in words only (A).
    pub fn ready_to_install(
        newest: &crate::update::Version,
        requests: async_channel::Sender<Request>,
    ) {
        let words = crate::update::told::ready(newest);
        let mut n = crakes();
        n.summary(&words.title).body(&words.body);
        opens_the_panel(n, requests);
    }

    pub fn no_tray(remedy: &crate::no_tray::Remedy, _requests: async_channel::Sender<Request>) {
        let mut n = crakes();
        n.summary(crate::no_tray::NOTIFICATION_TITLE)
            .body(remedy.notification());
        std::thread::spawn(move || {
            let _ = n.show();
        });
    }
}

/// The corncrake's call, "crex crex": two short rasps, made here (no sound
/// file to ship) and played with whatever the desktop has.
pub fn crex() {
    std::thread::spawn(|| {
        let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR") else {
            return;
        };
        let path = std::path::PathBuf::from(dir).join("crake/crex.wav");
        if !path.exists() {
            if let Some(d) = path.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            if std::fs::write(&path, call_wav()).is_err() {
                return;
            }
        }
        for player in ["pw-play", "paplay", "aplay"] {
            let played = std::process::Command::new(player)
                .arg(&path)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .is_ok_and(|s| s.success());
            if played {
                return;
            }
        }
    });
}

/// The call as a WAV file: 16-bit mono.
fn call_wav() -> Vec<u8> {
    wav(&call_samples(), RATE)
}

/// The call's sample rate: plenty for a rasp.
const RATE: u32 = 22_050;

/// Two rasping syllables of rapid clicks.
// literal: the call's sound, tuned by ear to a corncrake's rasp
fn call_samples() -> Vec<i16> {
    let mut samples: Vec<i16> = Vec::new();
    let mut noise = Noise(0x00c0_ffee);
    let ms = |m: f32| (RATE as f32 * m / 1000.) as usize;
    for syllable in 0..2 {
        // About 14 clicks in a fifth of a second: the rasp.
        for click in 0..14 {
            let len = ms(7.);
            for i in 0..len {
                let t = i as f32 / RATE as f32;
                let env = (1. - i as f32 / len as f32).powi(2);
                let tone = (t * 2200. * std::f32::consts::TAU).sin() * 0.5
                    + (t * 3300. * std::f32::consts::TAU).sin() * 0.25;
                let v = (tone + noise.next() * 0.6) * env * 0.33;
                samples.push((v * i16::MAX as f32) as i16);
            }
            let gap = ms(7.5) + (click % 3) * ms(0.6);
            samples.extend(std::iter::repeat_n(0, gap));
        }
        if syllable == 0 {
            samples.extend(std::iter::repeat_n(0, ms(160.)));
        }
    }
    samples
}

/// White noise from Marsaglia's xorshift (shifts 13, 17, 5): the same every
/// time, from -1 to 1.
struct Noise(u32);

impl Noise {
    const A: u32 = 13;
    const B: u32 = 17;
    const C: u32 = 5;

    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << Self::A;
        self.0 ^= self.0 >> Self::B;
        self.0 ^= self.0 << Self::C;
        (self.0 as f32 / u32::MAX as f32) * 2. - 1.
    }
}

/// 16-bit mono PCM samples at `rate` as a WAV (RIFF) file.
fn wav(samples: &[i16], rate: u32) -> Vec<u8> {
    /// "RIFF" and the file's size, then "WAVE".
    const PREAMBLE: u32 = 8;
    /// "WAVE", the fmt chunk (its header and 16 bytes) and the data chunk's
    /// header: what the RIFF size counts besides the samples.
    const HEADERS: u32 = 36;
    const FMT_LENGTH: u32 = 16;
    const PCM: u16 = 1;
    const MONO: u16 = 1;
    const SAMPLE: u16 = size_of::<i16>() as u16;
    const BITS: u16 = SAMPLE * u8::BITS as u16;
    let data_len = size_of_val(samples) as u32;
    let mut wav = Vec::with_capacity((PREAMBLE + HEADERS + data_len) as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(HEADERS + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&FMT_LENGTH.to_le_bytes());
    wav.extend_from_slice(&PCM.to_le_bytes());
    wav.extend_from_slice(&MONO.to_le_bytes());
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * u32::from(SAMPLE)).to_le_bytes()); // bytes a second
    wav.extend_from_slice(&SAMPLE.to_le_bytes()); // bytes a frame
    wav.extend_from_slice(&BITS.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        wav.extend_from_slice(&s.to_le_bytes());
    }
    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "Ask me first" and "another tunnel answered too" were notified even
    /// with "Say nothing" chosen (the identity pass's inventory, 2026-11-27).
    #[test]
    fn say_nothing_is_nothing_at_all() {
        let entry = |kind, message: String| LogEntry {
            ts: String::new(),
            kind,
            tunnel: Some("acme".into()),
            message,
            reason: None,
            hosts: vec!["10.62.0.18".into()],
            others: Vec::new(),
            short: None,
            race: None,
            outage: None,
        };
        let also = LogEntry {
            others: vec!["nordbank".into()],
            ..entry(
                LogKind::System,
                "Nordbank answers for 10.62.0.18 too.".into(),
            )
        };
        let cases = [
            (
                entry(LogKind::Routed, "Sent 10.62.0.18 through ACME.".into()),
                vec![Telling::Routed],
            ),
            (also, vec![Telling::AlsoAnswered]),
            (
                entry(LogKind::Asked, "10.62.0.18 needs ACME.".into()),
                vec![Telling::Asked],
            ),
            (
                entry(LogKind::System, crake_proto::needs_sign_in("ACME")),
                vec![Telling::Stopped],
            ),
            (
                entry(LogKind::System, crake_proto::LEFT_RUNNING.into()),
                vec![Telling::LeftRunning],
            ),
            (entry(LogKind::System, "ACME connected.".into()), vec![]),
        ];
        for (entry, told) in cases {
            for how in [Notify::Quiet, Notify::Crex, Notify::Discreet] {
                assert_eq!(tellings(&entry, how).collect::<Vec<_>>(), told, "{entry:?}");
            }
            let silent: Vec<_> = tellings(&entry, Notify::Nothing).collect();
            assert!(silent.is_empty(), "\"Say nothing\" told {silent:?}");
        }
    }

    /// As the approved design says it (notifications, I).
    #[test]
    fn a_discreet_alert_says_whether_it_needs_you() {
        for telling in [Telling::Routed, Telling::AlsoAnswered] {
            assert_eq!(telling.discreet_title(), "Crake changed a route.");
        }
        for telling in [
            Telling::Stopped,
            Telling::LeftRunning,
            Telling::ShortName,
            Telling::Asked,
        ] {
            assert_eq!(telling.discreet_title(), "Crake needs your attention.");
        }
    }

    /// It read "Keep it" until 2026-12-12: the name was looked for in the
    /// entry's message, and craked puts it in the reason.
    #[test]
    fn keep_names_the_tunnel_kept() {
        let model = crate::model::demo();
        let answered = LogEntry {
            ts: String::new(),
            kind: LogKind::System,
            tunnel: Some("acme".into()),
            message: "Nordbank answers for 10.62.0.18 too.".into(),
            reason: Some("Crake sent it through ACME, first in order. You can move it.".into()),
            hosts: vec!["10.62.0.18".into()],
            others: vec!["nordbank".into()],
            short: None,
            race: None,
            outage: None,
        };
        assert_eq!(keep_label(&answered, &model), "Keep ACME");
        assert!(
            route_body(&answered)
                .contains("Moving hosts, Undo and Redo are temporarily unavailable.")
        );
        assert!(!route_body(&answered).contains("You can move"));
    }

    #[test]
    fn the_call_is_a_short_wav() {
        let wav = super::call_wav();
        assert_eq!(&wav[..4], b"RIFF");
        let secs = (wav.len() - 44) as f32 / 2. / 22_050.;
        assert!((0.4..0.8).contains(&secs), "{secs} s");
    }
}
