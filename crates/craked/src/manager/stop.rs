//! How a tunnel's engine is stopped: keeping the sign-in for next time,
//! or logging off. Moved out of manager/mod.rs on 2026-12-04, when the
//! choice grew a case of OpenVPN's own and the file passed 700 lines.

/// How to stop openconnect.
#[derive(Debug, Clone, Copy)]
pub(super) enum Stop {
    /// SIGHUP: disconnect without logging the session off, so it can be
    /// resumed with the same cookie.
    KeepSession,
    /// SIGTERM: log off.
    LogOff,
}

/// A tunnel's sign-in when it's switched off.
pub(super) struct SignInNow {
    /// The person keeps their sign-in (the default).
    pub(super) keep: bool,
    /// A session is held (openconnect's; OpenVPN's token doesn't count:
    /// it may not have been read yet).
    pub(super) held: bool,
}

impl Stop {
    /// Switched off by the person: kept when they keep their sign-in and
    /// there's one to keep. OpenVPN keeps it even before its token was
    /// read: switched off a moment after connecting, it had logged off,
    /// and switching on asked for the password again (CI's Mac,
    /// 2026-12-04). openconnect with no session logs off: nothing could
    /// resume it.
    pub(super) fn switched_off(protocol: crate::config::Protocol, now: &SignInNow) -> Self {
        let openvpn = protocol == crate::config::Protocol::Openvpn;
        if now.keep && (now.held || openvpn) {
            Self::KeepSession
        } else {
            Self::LogOff
        }
    }
}
