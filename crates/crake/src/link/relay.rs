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
use gpui_kit::Global;

use super::place::ContainerName;
use crate::signin::{Ask, Event, Prompt, Reply};

/// How long the client is quiet before what it said is taken as a
/// question.
const QUIET: Duration = Duration::from_millis(400);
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
                Some(state) => self.escape = step(state, c),
                None => self.put(c),
            }
        }
        self.keep_last_lines();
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
            words: screen.shown(),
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
        docker
            .args(["exec", "-i", "-t", &self.container.0])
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
                    self.screen.add(&bytes);
                    fresh = true;
                }
                Ok(Heard::Window(Reply::Answer { text, .. })) => {
                    // Enter, as a terminal sends it.
                    let _ = self.master.write_all(format!("{text}\r").as_bytes());
                }
                Ok(Heard::Window(Reply::Cancel)) => {
                    let _ = self.child.kill();
                    let _ = self.child.wait();
                    return Ok(());
                }
                Ok(Heard::Ended) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return self.ended(run);
                }
                Err(mpsc::RecvTimeoutError::Timeout) if fresh => {
                    fresh = false;
                    let _ = run
                        .events
                        .send_blocking(Event::Prompt(prompt(&self.screen)));
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }

    /// The command ended: done, the tunnel waits for the VPN; or failed,
    /// in the client's last words.
    fn ended(mut self, run: &Run) -> Result<(), String> {
        let status = self.child.wait().map_err(|e| e.to_string())?;
        if status.success() {
            let _ = run.events.send_blocking(Event::Ran);
            return Ok(());
        }
        let shown = self.screen.shown();
        let last = shown.lines().rev().find(|l| !l.trim().is_empty());
        let container = &run.container.0;
        Err(match last {
            Some(words) => format!(
                "The command in {container} ended. The client said: \u{201c}{}\u{201d}",
                words.trim()
            ),
            None => format!("The command in {container} ended."),
        })
    }
}

#[cfg(test)]
#[path = "relay_tests.rs"]
mod tests;
