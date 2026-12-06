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
    /// words, and what its last line asks, as Crake recognised it
    /// (`link::asked`). Unix only, as the relay is (Windows: not-now.md).
    #[cfg(unix)]
    Client {
        asked: crate::link::asked::Asked,
        /// What its terminal showed since the last answer, the question
        /// last, and before it (design/proposals/client-words.html, B).
        words: crate::link::relay::Words,
    },
    /// A container's client asks to open a page on a host its tunnel
    /// hasn't opened before (design/proposals/sign-in-page-host.html, D):
    /// the page, and the host it was on until now when this one is on
    /// another domain. Unix only, as the relay is.
    #[cfg(unix)]
    OpenPage(PageAsked),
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

/// A container's client's page, asked about before it opens.
#[cfg(unix)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageAsked {
    pub page: crake_proto::link::page::Page,
    /// Where the client runs ("The client in nordbank-vpn…").
    pub container: crate::link::ContainerName,
    /// The host its pages were on until now, when this one is on another
    /// domain.
    pub moved_from: Option<crate::prefs::PageHost>,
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
    /// A container's client asks to open its sign-in page, its way back
    /// made (`link::relay`, Unix only): the window opens it, or asks first
    /// (`signin_view::page`).
    #[cfg(unix)]
    Page {
        page: crake_proto::link::page::Page,
        container: crate::link::ContainerName,
    },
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
