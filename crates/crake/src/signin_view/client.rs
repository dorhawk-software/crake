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
    let _ = events.send_blocking(crate::signin::Event::Failed(cant_run(spec)));
    async_channel::unbounded().0
}

/// Why the window goes no further: no command that reads, or (Windows,
/// not-now.md) no terminal to run one on yet.
fn cant_run(spec: &Spec) -> String {
    let display = &spec.display;
    if cfg!(unix) || spec.command.is_none() {
        format!(
            "{display} has no command Crake can run. Edit the tunnel, or sign in inside its container yourself."
        )
    } else {
        format!(
            "Crake can\u{2019}t run {display}\u{2019}s command on Windows yet. Sign in inside its container yourself."
        )
    }
}

/// An answer shown in dots, with Show.
pub(super) fn secret(ask: &Ask) -> bool {
    match ask {
        Ask::Secret | Ask::CertificatePassword { .. } => true,
        #[cfg(unix)]
        Ask::Client { secret, .. } => *secret,
        _ => false,
    }
}

/// A client's answer is typed as in its terminal: in mono.
pub(super) fn typed_as_in_a_terminal(ask: &Ask) -> bool {
    #[cfg(unix)]
    if matches!(ask, Ask::Client { .. }) {
        return true;
    }
    let _ = ask;
    false
}
