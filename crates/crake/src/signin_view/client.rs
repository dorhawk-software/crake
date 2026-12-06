//! The sign-in window for a container's client (decided I): its command
//! run here (`link::relay`), its own words shown, and an answer in dots
//! when it asks for a secret.

use gpui_kit::Context;

use crate::signin::{Ask, Reply, Spec};

use super::SignIn;
use super::checks::{CheckRow, Mark};
use crate::link::ContainerName;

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
        Ask::Client { asked, .. } => asked.secret(),
        _ => false,
    }
}

/// A container's client that couldn't connect, in the proposal's words
/// (another-machine-sign-in.html, "fail", for a client Crake doesn't
/// know): never the gateway's words, as Crake never saw the gateway.
#[derive(Debug, PartialEq)]
pub(super) struct ClientFailure {
    pub(super) title: String,
    pub(super) sentence: String,
    /// The container, set in mono where the sentence names it.
    pub(super) container: ContainerName,
    pub(super) rows: Vec<CheckRow>,
    /// "The client said: “Login failed.”", when it said something.
    pub(super) said_line: Option<String>,
}

/// How a container's sign-in failed at step `at` (`reason`: what Crake
/// knows; `said`: the client's last words, when its command ended badly).
/// None for any other tunnel, and past the sign-in (the tunnel's own
/// failure, said as for any tunnel).
pub(super) fn failure(
    spec: &Spec,
    // practices-allow types: the reason, as Stage::Failed holds it
    reason: &str,
    // practices-allow types: the step, as Stage::Failed counts it
    at: usize,
    // practices-allow types: the client's own words, shown as it said them
    said: Option<&str>,
) -> Option<ClientFailure> {
    // practices-allow types: the protocol's name as craked's API carries it
    if spec.protocol != "link" || at >= 2 {
        return None;
    }
    let container = ContainerName(
        crake_proto::link::machine(&spec.gateway).map_or(spec.gateway.clone(), |m| m.0),
    );
    let mut rows = Vec::new();
    if at >= 1 {
        rows.push(CheckRow {
            mark: Mark::Done,
            words: "Asked the client in".to_owned(),
            fact: Some(container.0.clone()),
        });
    }
    rows.push(CheckRow {
        mark: Mark::Failed,
        words: "Connection failed".to_owned(),
        fact: None,
    });
    let sentence = match said {
        Some(_) => format!(
            "The command in {} ended. Its own words are below.",
            container.0
        ),
        None => reason.to_owned(),
    };
    Some(ClientFailure {
        title: format!("Couldn\u{2019}t connect {}", spec.display),
        sentence,
        container,
        rows,
        said_line: said.map(|w| format!("The client said: \u{201c}{w}\u{201d}")),
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Nordbank, its client in the container nordbank-vpn.
    fn nordbank() -> Spec {
        Spec {
            tunnel: "nordbank".into(),
            display: "Nordbank".into(),
            gateway: "container:nordbank-vpn".into(),
            protocol: "link".into(),
            user: String::new(),
            auth_args: vec![],
            extra_args: vec![],
            user_agent: None,
            keyring: false,
            certificate_kept: false,
            openconnect: None,
            trusted: None,
            command: Some("nbvpn connect".into()),
        }
    }

    /// What Crake knows when the command ended without a word.
    const ENDED: &str = "The command in nordbank-vpn ended.";

    fn connection_failed() -> CheckRow {
        CheckRow {
            mark: Mark::Failed,
            words: "Connection failed".into(),
            fact: None,
        }
    }

    #[test]
    fn a_client_that_ended_badly_is_told_in_its_own_words() {
        let told = failure(&nordbank(), ENDED, 1, Some("Login failed.")).unwrap();
        let asked = CheckRow {
            mark: Mark::Done,
            words: "Asked the client in".into(),
            fact: Some("nordbank-vpn".into()),
        };
        assert_eq!(
            told,
            ClientFailure {
                title: "Couldn\u{2019}t connect Nordbank".into(),
                sentence: "The command in nordbank-vpn ended. Its own words are below.".into(),
                container: ContainerName("nordbank-vpn".into()),
                rows: vec![asked, connection_failed()],
                said_line: Some("The client said: \u{201c}Login failed.\u{201d}".into()),
            }
        );
    }

    #[test]
    fn a_command_that_said_nothing_or_never_ran_is_told_in_crake_s_words() {
        // Silent: Crake's own sentence, nothing quoted.
        let told = failure(&nordbank(), ENDED, 1, None).unwrap();
        assert_eq!(told.sentence, "The command in nordbank-vpn ended.");
        assert_eq!(told.said_line, None);
        // docker never ran: the client wasn't asked.
        let told = failure(&nordbank(), ENDED, 0, None).unwrap();
        assert_eq!(told.rows, [connection_failed()]);
    }

    #[test]
    fn other_tunnels_and_the_tunnel_s_own_failure_keep_the_gateway_s_card() {
        let gateway = Spec {
            protocol: "anyconnect".into(),
            ..nordbank()
        };
        assert_eq!(failure(&gateway, ENDED, 1, None), None);
        // Past the sign-in: the tunnel didn't come up, as for any tunnel.
        assert_eq!(failure(&nordbank(), ENDED, 2, None), None);
    }
}
