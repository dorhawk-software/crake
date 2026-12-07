//! Signing in: New tunnel finding the gateway, a wrong password asked
//! again, and switching on again with what each kind of gateway keeps.

use super::{Up, WAIT, sign_in_and_connect, state};
use crate::client::Command;

/// A wrong password is refused and asked again, saying so; the right one
/// connects.
pub(crate) async fn a_wrong_password_is_asked_again(up: &mut Up) {
    up.off().await;
    up.add_again().await;
    sign_in_and_connect(&mut up.app, up.gateway, &["hunter3", "hunter2"]).await;
    up.device = up.crake.device(up.name);
}

/// Switched off and on again: AnyConnect and OpenVPN connect with the
/// sign-in craked kept (the gateway's cookie, OpenVPN's token), asking
/// nothing; IPsec asks the password again (the app answers it from the
/// keyring, which these tests don't use).
pub(crate) async fn switching_on_again_uses_what_was_kept(up: &mut Up) {
    // OpenVPN's token can come a moment after "connected" (CI's Mac):
    // switched off before it, there's nothing to keep.
    if up.gateway.keeps_sign_in() {
        let name = up.name;
        up.app
            .within(WAIT, "a sign-in to keep", |m| {
                m.tunnels.iter().any(|t| t.name == name && t.signed_in)
            })
            .await;
    }
    up.off().await;
    let name = up.name;
    if !up.gateway.keeps_sign_in() {
        sign_in_and_connect(&mut up.app, up.gateway, &["hunter2"]).await;
    } else {
        // The flag may follow "off" by a moment (CI's Mac, 2026-10-20).
        up.app
            .until("its sign-in kept while off", |m| {
                m.tunnels.iter().any(|t| t.name == name && t.signed_in)
            })
            .await;
        up.app.send(Command::Connect(name.into()));
        up.app
            .within(WAIT, "connected with the kept sign-in", |m| {
                state(m, name) == "connected"
            })
            .await;
    }
    up.device = up.crake.device(name);
}

/// New tunnel's Detect against the AnyConnect gateway: an AnyConnect
/// gateway, and when its certificate runs out, read in a handshake (the
/// test gateway's is valid for ten years), well within its wait: on
/// Windows a read after the handshake waited out the rest of it (ACME's
/// gateway in the Windows VM, 2026-12-07: ~11 s, instant on a Mac).
pub(crate) async fn new_tunnel_finds_the_gateway_and_its_certificate(_up: &mut Up) {
    /// What finding it takes at most: two asks and a handshake, through
    /// CI's way to its gateways, in a second or two.
    const AT_MOST: std::time::Duration = std::time::Duration::from_secs(8);
    let gateway = super::platform::anyconnect_gateway();
    let started = std::time::Instant::now();
    let found = tokio::task::spawn_blocking(move || {
        crate::detect::gateway(&gateway, std::time::Duration::from_secs(15))
    })
    .await
    .unwrap();
    let took = started.elapsed();
    assert!(
        took < AT_MOST,
        "New tunnel took {took:?} to find the gateway (at most {AT_MOST:?}): {found:?}"
    );
    let crate::detect::Found::AnyConnect {
        expires: Some(expires),
        ..
    } = found
    else {
        panic!("not an AnyConnect gateway with a certificate: {found:?}");
    };
    let year = jiff::SignedDuration::from_hours(365 * 24);
    assert!(
        expires > jiff::Timestamp::now() + year,
        "valid for years: {expires}"
    );
}
