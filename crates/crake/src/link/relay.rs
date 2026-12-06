//! A container's client signed in from Crake (decided I; the sign-in
//! window's "raw" board, design/proposals/another-machine-sign-in.html):
//! the person's command runs in the container through `docker exec -it`,
//! on a pseudo-terminal of the app's own; each time the client stops on a
//! line, the window shows what it said and takes one answer, which is
//! typed into the terminal, never put on a command line or in the log.
//!
//! The command runs as long as the tunnel is on (a client like
//! openconnect holds the VPN in the foreground): the window may go, and
//! what the client says after is read and let go; switched off, it ends.
//!
//! Whether the client echoes an answer can't be seen from here: docker
//! puts this end of the terminal raw and the container's terminal echoes.
//! So the question's words decide the dots (`secret`); a deviation from
//! the proposal, written down in docs/engineering/another-machine.md.

use std::io::{Read, Write};
use std::process::{Child, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use crake_proto::link::command::Command;
use crake_proto::link::page::{self, Page};
use gpui_kit::Global;

use super::answer::WayBack;
use super::place::ContainerName;
use crate::signin::{Ask, Event, Prompt, Reply};

/// How long the client is quiet before what it said is taken as a
/// question.
pub const QUIET: Duration = Duration::from_millis(400);
/// The most lines of the client's words kept and shown.
const LINES_KEPT: usize = 40;
/// What a read of the terminal takes at most.
const CHUNK: usize = 4096;
/// The escape character, which starts a terminal's control sequences.
const ESC: char = '\u{1b}';
/// The bell, which ends an operating-system command sequence.
const BELL: char = '\u{7}';
/// Backspace.
const BACKSPACE: char = '\u{8}';
/// Ctrl-C, as a terminal sends it.
const INTERRUPT: u8 = 0x03;
/// How long the client gets to end on Ctrl-C (openconnect logs off and
/// puts its system back) before docker's end here is killed.
const INTERRUPT_WAIT: Duration = Duration::from_secs(5);
/// How often the client is looked at meanwhile.
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// The label of the one field the window shows.
pub const ANSWER: &str = "Your answer";

/// Tests: the docker the relay runs, a fake, never this computer's.
#[cfg(test)]
pub struct FakeDocker(pub std::path::PathBuf);

#[cfg(test)]
impl Global for FakeDocker {}

/// docker as the person runs it; tests: their fake; in demo mode,
/// CRAKE_DOCKER (development: a script that plays a client).
// practices-allow simple: it reads two of the app's globals, the tests' fake and the demo flag
pub fn docker(cx: &gpui_kit::App) -> std::process::Command {
    #[cfg(test)]
    if let Some(fake) = cx.try_global::<FakeDocker>() {
        return std::process::Command::new(&fake.0);
    }
    if cx.global::<crate::Shell>().demo
        && let Some(fake) = std::env::var_os("CRAKE_DOCKER")
    {
        return std::process::Command::new(fake);
    }
    super::docker()
}

/// The relays running, by tunnel: switched off, a tunnel's ends.
#[derive(Default)]
pub struct Relays(Vec<Relay>);

/// A relay running: whose, and where Don't connect reaches it.
struct Relay {
    // practices-allow types: the tunnel's name as craked's API carries it
    tunnel: String,
    replies: async_channel::Sender<Reply>,
}

impl Global for Relays {}

/// The client's words as a terminal would show them.
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    text: String,
    /// Inside a control sequence: what of it was read.
    escape: Option<Escape>,
    /// An operating system command's text, as far as it was read (at most
    /// a page's sequence long).
    // practices-allow types: a terminal sequence's own text, read here only
    osc: String,
    /// A page Crake's stand-in for the client's browser passed on, until
    /// the relay takes it.
    page: Option<Page>,
    /// How many of the kept lines came before the last answer, the line
    /// answered (its echo on it) last.
    // practices-allow types: a count of the kept lines, as `text` holds them
    answered: usize,
}

/// The client's words at a question, apart at the last answer
/// (design/proposals/client-words.html, B).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Words {
    /// Up to the last answer, the line answered last; empty at the first
    /// question.
    // practices-allow types: the client's own words, as its terminal shows them
    pub before: String,
    /// Since then, the question last.
    // practices-allow types: the client's own words, as its terminal shows them
    pub since: String,
}

/// Where a control sequence is, as it's read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Escape {
    /// Just after ESC.
    Start,
    /// `ESC [`, until a letter.
    Csi,
    /// `ESC ]`, until the bell or `ESC \`.
    Osc,
    /// ESC inside an OSC: `\` ends it.
    OscEsc,
}

impl Screen {
    /// `bytes` the client wrote, added.
    // practices-allow types: what the client wrote on its terminal, as bytes
    pub fn add(&mut self, bytes: &[u8]) {
        for c in String::from_utf8_lossy(bytes).chars() {
            match self.escape {
                Some(state) => {
                    let next = step(state, c);
                    self.in_osc(state, next, c);
                    self.escape = next;
                }
                None => self.put(c),
            }
        }
        self.keep_last_lines();
    }

    /// A page the client asked to open, taken once.
    pub fn page(&mut self) -> Option<Page> {
        self.page.take()
    }

    /// An operating system command read one character further: its text
    /// kept, and once it ends, a page of Crake's taken from it.
    fn in_osc(&mut self, state: Escape, next: Option<Escape>, c: char) {
        match (state, next) {
            (Escape::Osc, Some(Escape::Osc)) if self.osc.len() < OSC_KEPT => self.osc.push(c),
            (Escape::Osc | Escape::OscEsc, None) => {
                let osc = std::mem::take(&mut self.osc);
                if let Some(address) = osc.strip_prefix(PAGE)
                    && let Ok(page) = Page::read(address)
                {
                    // Two read at once: the first stays, as one read
                    // at a time would have it.
                    self.page.get_or_insert(page);
                }
            }
            _ => {}
        }
    }

    /// One character outside a control sequence.
    fn put(&mut self, c: char) {
        match c {
            ESC => self.escape = Some(Escape::Start),
            // A carriage return goes back to the line's start: what comes
            // next writes over it (a spinner, a progress line; `shown`).
            '\r' | '\n' => self.text.push(c),
            BACKSPACE => {
                if !self.text.ends_with('\n') {
                    self.text.pop();
                }
            }
            c if c.is_control() => {}
            c => self.text.push(c),
        }
    }

    /// The text as shown: each line as the last write over it left it.
    pub fn shown(&self) -> String {
        self.text
            .split('\n')
            // "a\r" then "\n": the line ends as it was; "a\rb": b over a.
            .map(|line| {
                let line = line.trim_end_matches('\r');
                line.rsplit_once('\r').map_or(line, |(_, after)| after)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// An answer was typed on the line the client is on: it, and every
    /// line before it, are "before" from now on.
    pub fn answered(&mut self) {
        self.answered = self.text.split('\n').count();
    }

    /// What it said before the last answer, and since.
    pub fn words(&self) -> Words {
        let shown = self.shown();
        // practices-allow types: the client's lines, as its terminal shows them
        let lines: Vec<&str> = shown.split('\n').collect();
        // Nothing new since the answer but its echo: that line asks.
        let at = self.answered.min(lines.len() - 1);
        Words {
            before: lines[..at].join("\n"),
            since: lines[at..].join("\n"),
        }
    }

    /// The line the client is on, not yet ended.
    pub fn last_line(&self) -> String {
        let shown = self.shown();
        shown
            .rsplit_once('\n')
            .map_or(shown.as_str(), |(_, last)| last)
            .to_owned()
    }

    fn keep_last_lines(&mut self) {
        if let Some((at, _)) = self.text.rmatch_indices('\n').nth(LINES_KEPT - 1) {
            let gone = self.text[..=at].matches('\n').count();
            self.answered = self.answered.saturating_sub(gone);
            self.text.drain(..=at);
        }
    }
}

/// A control sequence read one character further: None once it ended.
fn step(state: Escape, c: char) -> Option<Escape> {
    match state {
        Escape::Start => match c {
            '[' => Some(Escape::Csi),
            ']' => Some(Escape::Osc),
            // ESC and one character (ESC =, ESC 7…).
            _ => None,
        },
        // Parameters, then a final letter (or ~).
        Escape::Csi => (!c.is_ascii_alphabetic() && c != '~').then_some(Escape::Csi),
        Escape::Osc => match c {
            BELL => None,
            ESC => Some(Escape::OscEsc),
            _ => Some(Escape::Osc),
        },
        Escape::OscEsc => None,
    }
}

/// A page's sequence after its `ESC ]`.
const PAGE: &str = "7301;page;";
/// The most of an operating system command kept: a page's whole sequence.
const OSC_KEPT: usize = PAGE.len() + page::LONGEST;

/// The words of a question whose answer is a secret: dots, and Show.
// practices-allow types: words matched in the client's own text
const SECRET_WORDS: [&str; 5] = ["password", "passcode", "passphrase", "secret", "pin"];

/// Does the client's unfinished line ask for a secret?
pub fn secret(line: &str) -> bool {
    line.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| SECRET_WORDS.contains(&word))
}

/// What the window is shown when the client goes quiet: its words, and
/// the one field (dots when its line asks for a secret).
pub fn prompt(screen: &Screen) -> Prompt {
    let asks_secret = secret(&screen.last_line());
    Prompt {
        ask: Ask::Client {
            secret: asks_secret,
            words: screen.words(),
        },
        label: ANSWER.to_owned(),
        words: None,
        refused: false,
    }
}

/// What the relay hears: the client's output, its end, or the window.
enum Heard {
    // practices-allow types: what the client wrote on its terminal, as bytes
    Said(Vec<u8>),
    Ended,
    Window(Reply),
}

/// A command to run for a tunnel's sign-in, and where its words go.
pub struct Run {
    pub container: ContainerName,
    pub command: Command,
    pub events: async_channel::Sender<Event>,
}

impl Run {
    /// Crake's stand-in for the client's browser, put in its container
    /// for this sign-in (`stand_in`), and the way back for its page's
    /// answer (`answer`); without it the client's own browser opener
    /// runs, as before (the helper not found, or Docker refused the copy:
    /// said with CRAKE_DEBUG).
    fn stand_in(
        &self,
        program: &std::ffi::OsStr,
        exec: &mut std::process::Command,
    ) -> Option<WayBack> {
        let docker = || std::process::Command::new(program);
        let placed = super::image::helper_with(docker())
            .ok_or_else(|| "no helper for Docker's machine".to_owned())
            .and_then(|helper| super::stand_in::place(docker, &self.container, &helper));
        match placed {
            Ok(placed) => {
                placed.settings(exec);
                Some(WayBack::noted(program.to_owned(), self.container.clone()))
            }
            Err(why) => {
                crate::debug(&format!("the sign-in's browser stand-in: {why}"));
                None
            }
        }
    }

    /// Runs it with `program` (docker as the person runs it; tests: a
    /// fake), on a thread of its own; the answers come back through what
    /// it returns.
    pub fn start(self, program: std::process::Command) -> async_channel::Sender<Reply> {
        let (replies, incoming) = async_channel::unbounded();
        std::thread::Builder::new()
            .name("relay".into())
            .spawn(move || {
                if let Err(why) = self.run(program, &incoming) {
                    let _ = self.events.send_blocking(Event::Failed(why));
                }
            })
            .expect("a thread for the relay");
        replies
    }

    /// `docker exec -it <container> <words>` on a pseudo-terminal, until
    /// it ends or the window says Don't connect; Err when it couldn't run.
    fn run(
        &self,
        mut docker: std::process::Command,
        window: &async_channel::Receiver<Reply>,
    ) -> Result<(), String> {
        let couldnt = |e: std::io::Error| format!("Crake couldn\u{2019}t run docker: {e}.");
        let pty = crake_os::unix::open_pty().map_err(couldnt)?;
        let program = docker.get_program().to_owned();
        docker.args(["exec", "-i", "-t"]);
        let way_back = self.stand_in(&program, &mut docker);
        docker
            .arg(&self.container.0)
            .args(self.command.0.iter().map(|w| &w.0))
            .stdin(Stdio::from(pty.terminal.try_clone().map_err(couldnt)?))
            .stdout(Stdio::from(pty.terminal.try_clone().map_err(couldnt)?))
            .stderr(Stdio::from(pty.terminal));
        let child = docker.spawn().map_err(couldnt)?;
        // The terminal's copies go with the Command: once the client ends,
        // reading the master ends too.
        drop(docker);
        let _ = self.events.send_blocking(Event::Reached);
        let master = std::fs::File::from(pty.master);
        let heard = listen(&master, window).map_err(couldnt)?;
        Running {
            child,
            master,
            screen: Screen::default(),
            opened: false,
            way_back,
        }
        .relay(&heard, self)
    }
}

impl Relays {
    /// `tunnel`'s relay, `replies` its way in; one before it ends.
    // practices-allow types: the tunnel's name as craked's API carries it
    pub fn add(&mut self, tunnel: &str, replies: async_channel::Sender<Reply>) {
        self.end(tunnel);
        self.0.push(Relay {
            tunnel: tunnel.to_owned(),
            replies,
        });
    }

    /// Switched off: the tunnel's relay ends, its command with it.
    // practices-allow types: the tunnel's name as craked's API carries it
    pub fn end(&mut self, tunnel: &str) {
        if let Some(at) = self.0.iter().position(|r| r.tunnel == tunnel) {
            let _ = self.0.remove(at).replies.send_blocking(Reply::Cancel);
        }
    }
}

/// The client's output and the window's replies, on one channel.
fn listen(
    master: &std::fs::File,
    window: &async_channel::Receiver<Reply>,
) -> std::io::Result<mpsc::Receiver<Heard>> {
    let (tx, rx) = mpsc::channel();
    let mut reading = master.try_clone()?;
    let said = tx.clone();
    std::thread::spawn(move || {
        let mut buf = [0u8; CHUNK];
        // A pseudo-terminal whose program ended reads EIO, not 0.
        while let Ok(n @ 1..) = reading.read(&mut buf) {
            if said.send(Heard::Said(buf[..n].to_vec())).is_err() {
                return;
            }
        }
        let _ = said.send(Heard::Ended);
    });
    let window = window.clone();
    std::thread::spawn(move || {
        while let Ok(reply) = window.recv_blocking() {
            if tx.send(Heard::Window(reply)).is_err() {
                return;
            }
        }
    });
    Ok(rx)
}

/// The command running, the app's end of its terminal, and what the
/// client said so far.
struct Running {
    child: Child,
    master: std::fs::File,
    screen: Screen,
    /// A page was passed on in this sign-in: one is, never a second.
    opened: bool,
    /// Where its answer comes back, when Crake's stand-in is in place.
    way_back: Option<WayBack>,
}

impl Running {
    /// What the client says, to the window when it goes quiet; the
    /// window's answers, typed in. Ends with the client, or on Don't
    /// connect.
    fn relay(mut self, heard: &mpsc::Receiver<Heard>, run: &Run) -> Result<(), String> {
        let mut fresh = false;
        loop {
            match heard.recv_timeout(QUIET) {
                Ok(Heard::Said(bytes)) => {
                    self.said(&bytes, run);
                    fresh = true;
                }
                Ok(Heard::Window(Reply::Answer { text, .. })) => {
                    self.screen.answered();
                    // Enter, as a terminal sends it.
                    let _ = self.master.write_all(format!("{text}\r").as_bytes());
                }
                // Don't connect, or ended from elsewhere (switched off, or
                // a sign-in opened anew): the window goes with it. Until
                // 2026-12-05 it heard nothing and waited on.
                Ok(Heard::Window(Reply::Cancel)) => {
                    self.interrupt();
                    let _ = run.events.send_blocking(Event::Failed("Cancelled.".into()));
                    return Ok(());
                }
                Ok(Heard::Ended) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return self.ended(run);
                }
                Err(mpsc::RecvTimeoutError::Timeout) if fresh && self.asks() => {
                    fresh = false;
                    let _ = run
                        .events
                        .send_blocking(Event::Prompt(prompt(&self.screen)));
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }

    /// Ends the client in its container: Ctrl-C through its terminal,
    /// which the container's terminal turns into an interrupt. Killing
    /// docker here alone left it running there (Docker doesn't pass that
    /// on: until 2026-12-05 a switched-off tunnel's openconnect held the
    /// VPN on in its container). docker's end is killed only if the
    /// client hasn't ended within INTERRUPT_WAIT (one that ignores Ctrl-C
    /// then goes on in its container).
    fn interrupt(&mut self) {
        let _ = self.master.write_all(&[INTERRUPT]);
        let end = std::time::Instant::now() + INTERRUPT_WAIT;
        while std::time::Instant::now() < end {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(LOOK_EVERY);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// The client's words read; the first page it opens in this sign-in
    /// goes to the window, its answer's way back made first.
    // practices-allow types: what the client wrote on its terminal, as bytes
    fn said(&mut self, bytes: &[u8], run: &Run) {
        self.screen.add(bytes);
        let Some(page) = self.screen.page() else {
            return;
        };
        if std::mem::replace(&mut self.opened, true) {
            return;
        }
        let made = self.way_back.as_mut().map_or(Ok(()), WayBack::open);
        let _ = run.events.send_blocking(match made {
            Ok(()) => Event::Page {
                page,
                container: run.container.clone(),
            },
            Err(why) => Event::Failed(why),
        });
    }

    /// Is the client, gone quiet, asking something? With a page open it
    /// waits for the browser: only a line left unfinished (a typed
    /// answer's) is a question then.
    fn asks(&self) -> bool {
        !self.opened || !self.screen.last_line().trim().is_empty()
    }

    /// The command ended: done, the tunnel waits for the VPN; or failed,
    /// in the client's last words (Err when it said none).
    fn ended(mut self, run: &Run) -> Result<(), String> {
        let status = self.child.wait().map_err(|e| e.to_string())?;
        // Crake's copies leave the container before the window hears.
        drop(self.way_back.take());
        if status.success() {
            let _ = run.events.send_blocking(Event::Ran);
            return Ok(());
        }
        let shown = self.screen.shown();
        let Some(last) = shown.lines().rev().find(|l| !l.trim().is_empty()) else {
            return Err(format!("The command in {} ended.", run.container.0));
        };
        let _ = run.events.send_blocking(Event::ClientEnded {
            container: run.container.clone(),
            said: last.trim().to_owned(),
        });
        Ok(())
    }
}

#[cfg(test)]
#[path = "relay_tests.rs"]
mod tests;
