//! The fetch itself: the system's curl, told what's allowed, its own
//! settings left unread (`-q`). The body comes on stdout, read up to
//! `LARGEST`; what curl knows about it (where it ended up, its type, the
//! status) follows it, after a line of Crake's own.

use std::io::Read;
use std::process::{Command, Stdio};

use std::path::Path;

use super::proxy::Proxy;
use super::{Host, LARGEST, NotTaken};

const MARK: &str = "\n@@crake-fetch@@\n";
/// Room for curl's facts after the body: an address, a type, a status.
const FACTS_ROOM: usize = 4096;
/// How long the whole fetch may take, in seconds.
const MAX_SECS: u32 = 20;
/// How many redirects curl follows.
const MAX_REDIRECTS: u32 = 5;

/// What came back.
#[derive(Debug)]
pub struct Answer {
    // practices-allow types: an HTTP body, as bytes
    pub body: Vec<u8>,
    /// The server said it's HTML.
    pub html: bool,
    /// The server it ended at, if curl said.
    pub host: Option<Host>,
}

/// curl's exit codes Crake tells apart (its man page, EXIT CODES).
mod exit {
    pub const UNSUPPORTED_PROTOCOL: i32 = 1;
    pub const NO_SUCH_HOST: i32 = 6;
    pub const NO_ANSWER: i32 = 7;
    pub const HTTP_ERROR: i32 = 22;
    pub const TIMED_OUT: i32 = 28;
    pub const TLS_FAILED: i32 = 35;
    pub const TOO_MANY_REDIRECTS: i32 = 47;
    pub const NAME_MISMATCH: i32 = 51;
    pub const UNTRUSTED: i32 = 60;
    pub const TOO_LARGE: i32 = 63;
}

/// HTTP's "sign in first" answers.
const UNAUTHORIZED: u16 = 401;
const FORBIDDEN: u16 = 403;

/// The arguments: `-q` first (curl reads no .curlrc), https only, even
/// after a redirect.
// practices-allow types: curl's own command line
pub fn args(address: &str, proxy: Option<&Proxy>, roots: Option<&Path>) -> Vec<String> {
    // practices-allow types: curl's own command line
    let mut args: Vec<String> = [
        "-q",
        "--silent",
        "--fail",
        "--location",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
    ]
    .map(str::to_owned)
    .into();
    args.extend([
        "--max-redirs".into(),
        MAX_REDIRECTS.to_string(),
        "--max-filesize".into(),
        LARGEST.to_string(),
        "--max-time".into(),
        MAX_SECS.to_string(),
    ]);
    if let Some(proxy) = proxy {
        args.extend(["--proxy".into(), proxy.url.clone()]);
        if !proxy.except.is_empty() {
            args.extend(["--noproxy".into(), proxy.except.join(",")]);
        }
    }
    if let Some(roots) = roots {
        args.extend(["--cacert".into(), roots.display().to_string()]);
    }
    args.extend([
        "--write-out".into(),
        format!("{MARK}%{{url_effective}}\n%{{content_type}}\n%{{http_code}}\n"),
        address.to_owned(),
    ]);
    args
}

/// Run curl at `address`.
pub fn get(address: &super::Address) -> Result<Answer, NotTaken> {
    let mut cmd = Command::new("curl");
    cmd.args(args(
        &address.whole,
        super::proxy::system().as_ref(),
        roots().as_deref(),
    ))
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::null());
    crate::sys::no_console(&mut cmd);
    let mut child = cmd.spawn().map_err(|_| {
        NotTaken::Said(
            "Crake needs curl to get a profile from an address, and this computer doesn\u{2019}t have it."
                .into(),
        )
    })?;
    let mut out = Vec::new();
    let most = LARGEST + MARK.len() + FACTS_ROOM;
    let stdout = child.stdout.take().expect("stdout is piped");
    let read = stdout.take(most as u64).read_to_end(&mut out);
    let _ = child.kill();
    let code = child.wait().ok().and_then(|s| s.code());
    if read.is_err() {
        return Err(NotTaken::Said(format!(
            "Crake couldn\u{2019}t read what {} sent.",
            address.host
        )));
    }
    outcome(&address.host, code, &out)
}

/// What curl's exit and output say, for a fetch from `asked`.
// practices-allow types: curl's output, as bytes
pub fn outcome(asked: &Host, code: Option<i32>, out: &[u8]) -> Result<Answer, NotTaken> {
    let output = Output::of(out);
    let mut facts = output.facts.lines();
    let host = facts
        .next()
        .and_then(|url| super::Address::parse(url).ok())
        .map(|a| a.host);
    let html = facts
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
        // practices-allow types: HTTP's media type for a web page
        .starts_with("text/html");
    let status: u16 = facts
        .next()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or_default();
    let at = host.clone().unwrap_or_else(|| asked.clone());
    let Some(code) = code else {
        return Err(NotTaken::Said(format!(
            "Crake stopped getting the profile from {at}."
        )));
    };
    if code == 0 && output.body.len() <= LARGEST {
        return Ok(Answer {
            body: output.body.to_vec(),
            html,
            host,
        });
    }
    Err(not_taken(at, code, status))
}

/// A fetch that ended with curl's `code` (0: too large) and HTTP's `status`.
fn not_taken(at: Host, code: i32, status: u16) -> NotTaken {
    match code {
        0 | exit::TOO_LARGE => NotTaken::Said(format!(
            "{at} sent more than 1 MB, which isn\u{2019}t an OpenVPN profile."
        )),
        exit::HTTP_ERROR if matches!(status, UNAUTHORIZED | FORBIDDEN) => NotTaken::TurnedDown(at),
        exit::HTTP_ERROR => NotTaken::Said(format!(
            "{at} has no profile at that address (it answered {status})."
        )),
        exit::UNTRUSTED | exit::NAME_MISMATCH => NotTaken::Untrusted(at),
        code => NotTaken::Said(failed(&at, code)),
    }
}

/// The other failures, for people.
fn failed(at: &Host, code: i32) -> String {
    match code {
        exit::UNSUPPORTED_PROTOCOL => format!(
            "{at} sent Crake on to an address that isn\u{2019}t https, so Crake took no profile from it."
        ),
        exit::NO_SUCH_HOST => format!("This computer can\u{2019}t find {at}. Check the address."),
        exit::NO_ANSWER => format!("{at} didn\u{2019}t answer."),
        exit::TIMED_OUT => {
            format!("{at} didn\u{2019}t send the profile within {MAX_SECS} seconds.")
        }
        exit::TLS_FAILED => format!("Crake couldn\u{2019}t make a secure connection to {at}."),
        exit::TOO_MANY_REDIRECTS => {
            format!("{at} sent Crake on more than {MAX_REDIRECTS} times, so it stopped.")
        }
        _ => format!("Crake couldn\u{2019}t get the profile from {at} (curl ended with {code})."),
    }
}

/// curl's output: the body, then its facts after the last mark.
struct Output<'a> {
    body: &'a [u8],
    facts: String,
}

impl<'a> Output<'a> {
    fn of(out: &'a [u8]) -> Self {
        let mark = MARK.as_bytes();
        match out.windows(mark.len()).rposition(|w| w == mark) {
            Some(at) => Self {
                body: &out[..at],
                facts: String::from_utf8_lossy(&out[at + mark.len()..]).into_owned(),
            },
            None => Self {
                body: out,
                facts: String::new(),
            },
        }
    }
}

/// The authorities curl is to trust: on a Mac, the system's bundle and
/// the Keychain's own (as openconnect is given them, `sys::trusted_cafile`);
/// elsewhere curl's own store (None).
fn roots() -> Option<std::path::PathBuf> {
    let keychain = crate::sys::trusted_cafile()?;
    // macOS's own bundle, which its curl reads when given no other.
    let mut pem = std::fs::read("/etc/ssl/cert.pem").unwrap_or_default();
    pem.extend(std::fs::read(&keychain).ok()?);
    let path = crate::sys::private_dir().ok()?.join("fetch-roots.pem");
    crate::sys::write_private(&path, &pem).ok()?;
    Some(path)
}
