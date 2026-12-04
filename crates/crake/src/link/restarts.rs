//! The client's container restarting: the helper joined its network, which
//! went with it, so it's left in a network that no longer exists. While a
//! tunnel through another machine is on, the app follows the client's
//! starts (`docker events`), and each switches the tunnel off and on again.

use std::io::{BufRead, BufReader};
use std::process::{Child, Stdio};

use super::place::ContainerName;
use crate::Request;

/// `docker events` for the client's starts, one line each.
pub fn events_args(
    client: &ContainerName,
    // practices-allow types: a command line, as a process takes it
) -> Vec<String> {
    [
        "events",
        "--filter",
        &format!("container={}", client.0),
        "--filter",
        "event=start",
        "--format",
        "{{.Action}}",
    ]
    .map(str::to_owned)
    .to_vec()
}

/// Follows the client's starts, each asking for `tunnel` off and on again,
/// until the returned process is stopped.
pub fn follow(
    // practices-allow types: the tunnel's name as craked's API carries it
    tunnel: &str,
    client: &ContainerName,
    requests: async_channel::Sender<Request>,
) -> std::io::Result<Child> {
    let mut events = super::docker()
        .args(events_args(client))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let starts = events.stdout.take().expect("asked for a pipe");
    let tunnel = tunnel.to_owned();
    std::thread::spawn(move || {
        for _ in BufReader::new(starts).lines().map_while(Result::ok) {
            if requests
                .send_blocking(Request::Reconnect(tunnel.clone()))
                .is_err()
            {
                return;
            }
        }
    });
    Ok(events)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_clients_starts_are_followed() {
        assert_eq!(
            events_args(&ContainerName("acme-vpn".into())).join(" "),
            "events --filter container=acme-vpn --filter event=start --format {{.Action}}"
        );
    }
}
