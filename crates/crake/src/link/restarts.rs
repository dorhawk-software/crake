//! The client's container restarting: the helper joined its network, which
//! went with it, so it's left in a network that no longer exists. While a
//! tunnel through another machine is on, the app follows the client's
//! starts (`docker events`), and each switches the tunnel off and on again.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command as Process, Stdio};

use super::Place;
use crate::Request;

/// `docker events` for the client's starts, one line each.
// practices-allow types: a command line, as a process takes it
pub fn events_args(place: &Place) -> Vec<String> {
    let Place::Container { name, .. } = place;
    [
        "events",
        "--filter",
        &format!("container={name}"),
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
    place: &Place,
    requests: async_channel::Sender<Request>,
) -> std::io::Result<Child> {
    let mut events = Process::new("docker")
        .args(events_args(place))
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
    use crake_proto::link::Device;

    use super::*;

    #[test]
    fn only_the_clients_starts_are_followed() {
        let place = Place::Container {
            name: "acme-vpn".into(),
            device: Device("tun0".into()),
        };
        assert_eq!(
            events_args(&place).join(" "),
            "events --filter container=acme-vpn --filter event=start --format {{.Action}}"
        );
    }
}
