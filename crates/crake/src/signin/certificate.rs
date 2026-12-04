//! The certificate Crake keeps in the keyring for a tunnel.

/// Why sign-in stops before it starts: the tunnel's certificate is the one
/// kept in the keyring, and none is. openconnect would connect without one
/// and fail on something else (a colleague's first tunnel, 2026-11-30).
pub const NONE_KEPT: &str = "no certificate is kept for this tunnel";

/// Whether that is why a sign-in failed.
pub fn none_kept(sentence: &str) -> bool {
    // practices-allow types: why a sign-in failed is one sentence, the engines' own among them
    sentence == NONE_KEPT
}

#[cfg(test)]
mod tests {
    use super::super::*;

    /// A tunnel whose certificate is kept, with none in the keyring: said,
    /// and openconnect isn't run (this one doesn't exist).
    #[test]
    fn a_kept_certificate_that_isnt_there_is_said() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let (events, _shown) = async_channel::unbounded();
        let (_answer, replies) = async_channel::unbounded();
        let mut spec = Spec {
            tunnel: "acme".into(),
            display: "ACME".into(),
            gateway: "gw".into(),
            protocol: "anyconnect".into(),
            user: String::new(),
            auth_args: vec![],
            extra_args: vec![],
            user_agent: None,
            keyring: false,
            certificate_kept: true,
            openconnect: Some("/nonexistent/openconnect".into()),
            trusted: None,
            command: None,
        };
        let said = run(&spec, &events, &replies, &rt).unwrap_err();
        assert_eq!(said, super::NONE_KEPT);
        // Any other tunnel gets as far as openconnect.
        spec.certificate_kept = false;
        let said = run(&spec, &events, &replies, &rt).unwrap_err();
        assert_ne!(said, super::NONE_KEPT);
    }
}
