//! The sign-in window for a container's client (decided I): its command
//! run here (`link::relay`), its own words shown, and an answer in dots
//! when it asks for a secret.

use gpui_kit::Context;

use crate::signin::{Ask, Reply, Spec};

use super::SignIn;

/// A container's sign-in command run, and kept as the tunnel's until it's
/// switched off. Elsewhere than Unix (or with no command, or one that no
/// longer reads), the window says so and goes no further.
pub(super) fn relayed(
    spec: &Spec,
    events: async_channel::Sender<crate::signin::Event>,
    cx: &mut Context<SignIn>,
) -> async_channel::Sender<Reply> {
    #[cfg(unix)]
    {
        use crake_proto::link::command::Command;
        let command = spec.command.as_deref().map(Command::read);
        let container = crake_proto::link::machine(&spec.gateway);
        if let (Some(Ok(Some(command))), Some(container)) = (command, container) {
            let replies = crate::link::relay::Run {
                container: crate::link::ContainerName(container.0),
                command,
                events,
            }
            .start(crate::link::relay::docker(cx));
            cx.default_global::<crate::link::relay::Relays>()
                .add(&spec.tunnel, replies.clone());
            return replies;
        }
    }
    let _ = cx;
    let _ = events.send_blocking(crate::signin::Event::Failed(format!(
        "{} has no command Crake can run. Edit the tunnel, or sign in inside its container yourself.",
        spec.display
    )));
    async_channel::unbounded().0
}

/// An answer shown in dots, with Show.
pub(super) fn secret(ask: &Ask) -> bool {
    matches!(
        ask,
        Ask::Secret | Ask::CertificatePassword { .. } | Ask::Client { secret: true, .. }
    )
}
