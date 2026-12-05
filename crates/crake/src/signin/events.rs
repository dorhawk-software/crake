//! What a sign-in says to its window, and what the window answers: the
//! questions (`Ask`, `Prompt`), how it goes (`Event`) and the answers
//! (`Reply`). Moved out of signin/mod.rs on 2026-12-04, unchanged, when a
//! container's client (`link::relay`) took it past 700 lines.

use std::path::PathBuf;

use crake_proto::Session;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// The certificate's password (asked by openconnect, not the gateway).
    CertificatePassword {
        /// The certificate came from a file that could be kept in the keyring.
        from_file: Option<PathBuf>,
        /// The last password tried didn't open it.
        retry: bool,
        /// ... and it was the keyring's, not one the user typed.
        kept: bool,
    },
    Secret,
    Text,
    /// A container's client Crake doesn't know (`link::relay`): its own
    /// words, and one answer, in dots when it asks for a secret. Unix
    /// only, as the relay is (Windows: not-now.md).
    #[cfg(unix)]
    Client {
        secret: bool,
        /// What its terminal shows, the question last.
        words: String,
    },
    Choice(Vec<String>),
    /// openconnect, or craked for IPsec, can't verify the gateway's
    /// certificate (design/proposals/ipsec-certificates.html, 3).
    TrustServer {
        fingerprint: Option<String>,
        /// Whose certificate it is and who signed it ("For
        /// gw.nordbank.example, signed by “Nordbank Root CA”."), when known.
        about: Option<String>,
        /// The day the certificate it replaces was trusted ("21 October"):
        /// it changed since.
        trusted_on: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt {
    pub ask: Ask,
    /// The field's label, e.g. "Username".
    pub label: String,
    /// The gateway's own words before the question, if any.
    pub words: Option<String>,
    /// Asked again: the gateway refused what was given (OpenVPN's sign-in).
    pub refused: bool,
}

#[derive(Clone, Debug)]
pub enum Event {
    Reached,
    Prompt(Prompt),
    Done(Session),
    Failed(String),
    /// OpenVPN 3: connected: the session (its openvpn3 path) and its
    /// device and DNS for craked (`ovpn3`).
    Attached(String, std::collections::HashMap<String, String>),
    /// OpenVPN: a sign-in page opened in the browser (its address).
    Browser(String),
    /// A container's sign-in command finished well: the tunnel comes up
    /// once its VPN does (`link::relay`, Unix only).
    #[cfg(unix)]
    Ran,
    /// A container's sign-in command ended badly: where, and the client's
    /// last words (`link::relay`, Unix only).
    #[cfg(unix)]
    ClientEnded {
        container: crate::link::ContainerName,
        // practices-allow types: the client's own words, shown as it said them
        said: String,
    },
}

#[derive(Clone, Debug)]
pub enum Reply {
    Answer {
        text: String,
        remember: bool,
        keep_certificate: bool,
    },
    Cancel,
}
