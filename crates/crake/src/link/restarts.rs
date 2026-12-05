//! The client's container stopping and starting. Stopped, the panel says
//! so and offers to start it (another-machine/prototype.html, G). Started
//! again: the helper joined its network, which went with the old one, so
//! it's left in a network that no longer exists, and the tunnel is
//! switched off and on again. While a tunnel through another machine is
//! on, the app follows the client (`docker events`).

use std::io::{BufRead, BufReader};
use std::process::{Child, Stdio};

use gpui_kit::App;

use super::place::ContainerName;
use crate::Request;
use crate::model::machine::{self, Event};

/// `docker events` for the client's starts and ends (a stop, a crash or a
/// restart's first half: each ends with `die`), one line each.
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
        "--filter",
        "event=die",
        "--format",
        "{{.Action}}",
    ]
    .map(str::to_owned)
    .to_vec()
}

/// What a line of `docker events` says of the client.
fn event(line: &str) -> Option<Event> {
    match line {
        // practices-allow types: Docker's word for the event, as it prints it
        "start" => Some(Event::Started),
        // practices-allow types: Docker's word for the event, as it prints it
        "die" => Some(Event::Stopped),
        _ => None,
    }
}

/// Follows the client, each start and end said to the app, until the
/// returned process is stopped.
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
    let said = events.stdout.take().expect("asked for a pipe");
    let tunnel = tunnel.to_owned();
    std::thread::spawn(move || {
        let lines = BufReader::new(said).lines().map_while(Result::ok);
        for heard in lines.filter_map(|l| event(&l)) {
            if requests
                .send_blocking(Request::Machine(tunnel.clone(), heard))
                .is_err()
            {
                return;
            }
        }
    });
    Ok(events)
}

/// What Docker said, kept with the tunnel; started again, the tunnel is
/// switched off and on again.
pub fn heard(
    // practices-allow types: the tunnel's name as craked's API carries it
    tunnel: String,
    event: Event,
    cx: &mut App,
) {
    let model = cx.global::<crate::Shell>().model.clone();
    model.update(cx, |m, cx| {
        machine::hear(&mut m.tunnels, &tunnel, event.into());
        cx.notify();
    });
    match event {
        Event::Started => {
            let requests = cx.global::<crate::Shell>().requests.clone();
            requests.send_blocking(Request::Reconnect(tunnel)).ok();
        }
        // The Log window's "acme-vpn stopped.": craked writes the log.
        Event::Stopped => {
            let commands = cx.global::<crate::Shell>().commands.clone();
            commands
                .send_blocking(crate::client::Command::MachineStopped(tunnel))
                .ok();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_clients_starts_are_followed() {
        assert_eq!(
            events_args(&ContainerName("acme-vpn".into())).join(" "),
            "events --filter container=acme-vpn --filter event=start --filter event=die --format {{.Action}}"
        );
    }

    #[test]
    fn a_start_and_an_end_are_heard_and_nothing_else() {
        assert_eq!(event("start"), Some(Event::Started));
        assert_eq!(event("die"), Some(Event::Stopped));
        assert_eq!(event("restart"), None);
    }
}
