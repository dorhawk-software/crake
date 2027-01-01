//! Starting and ending a link tunnel's helper. Unix: its stdin and stdout
//! are one end of a socketpair, the other crossing to craked as a
//! descriptor; Windows: three pipes, whose handles craked takes over (its
//! loopback port can't carry them).

use std::process::{Child, Stdio};
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::{App, Global};

use super::place::{Container, Ssh};
use super::ssh::Remote;
use super::{Place, docker_args, image};
use crate::client::{Command, LinkEnds, Tunnel};
use crate::model::machine;
use crate::requests::quit::Names;

/// How long a helper has to end by itself once craked let go of the
/// link (its stdin closes, it ends, `--rm` removes its container) before
/// it's stopped.
const ENDS_WITHIN: Duration = Duration::from_secs(10);
/// How often an ending helper is looked at.
const LOOK_EVERY: Duration = Duration::from_millis(200);

/// A helper this app started: `docker run` or `ssh` as the person, and
/// for a container `docker events` following its client's restarts.
struct Helper {
    // practices-allow types: the tunnel's name as craked's API carries it
    tunnel: String,
    process: Child,
    events: Option<Child>,
}

/// The helpers running.
#[derive(Default)]
struct Running(Vec<Helper>);

impl Global for Running {}

/// A helper just started, what follows its client (a container's), and
/// craked's ends of it.
pub struct Started {
    pub process: Child,
    pub events: Option<Child>,
    pub ends: LinkEnds,
}

/// Switched on: the helper's image made if it isn't there, the helper
/// started, and craked given its ends of the link.
pub fn on(tunnel: &Tunnel, cx: &mut App) {
    // The press answers at once: making the image the first time takes a
    // second or two before craked has anything to say.
    shown(&tunnel.name, true, cx);
    let tunnel = tunnel.clone();
    let requests = cx.global::<crate::Shell>().requests.clone();
    cx.spawn(async move |cx| {
        let started = cx
            .background_executor()
            .spawn({
                let tunnel = tunnel.clone();
                async move { launch(&tunnel, requests) }
            })
            .await;
        cx.update(|cx| started_or_not(&tunnel, started, cx))
    })
    .detach();
}

/// The helper running, kept, and craked given its ends; or why not.
fn started_or_not(tunnel: &Tunnel, started: Result<Started, String>, cx: &mut App) {
    match started {
        Ok(Started {
            process,
            events,
            ends,
        }) => {
            cx.default_global::<Running>().0.push(Helper {
                tunnel: tunnel.name.clone(),
                process,
                events,
            });
            let commands = cx.global::<crate::Shell>().commands.clone();
            commands
                .send_blocking(Command::OpenLink(tunnel.name.clone(), Arc::new(ends)))
                .ok();
        }
        Err(why) => {
            shown(&tunnel.name, false, cx);
            let model = cx.global::<crate::Shell>().model.clone();
            model.update(cx, |m, cx| {
                m.failed = Some((why, std::time::Instant::now()));
                cx.notify();
            });
        }
    }
}

/// The tunnel shown connecting (`starting`) or off again, until craked
/// says otherwise.
fn shown(name: &str, starting: bool, cx: &mut App) {
    let model = cx.global::<crate::Shell>().model.clone();
    model.update(cx, |m, cx| {
        if let Some(t) = m.tunnels.iter_mut().find(|t| t.name == name) {
            t.state = if starting { "connecting" } else { "off" }.into();
        }
        cx.notify();
    });
}

/// Switched off: craked lets go of the link, and the helper, its stdin
/// closed, ends; one that doesn't is stopped.
pub fn off(name: &str, cx: &mut App) {
    // Its client's sign-in command, if one runs, ends too.
    #[cfg(unix)]
    cx.default_global::<super::relay::Relays>().end(name);
    let running = &mut cx.default_global::<Running>().0;
    let Some(at) = running.iter().position(|h| h.tunnel == name) else {
        return;
    };
    let Helper {
        process, events, ..
    } = running.remove(at);
    cx.background_executor()
        .spawn(async move { stop(process, events) })
        .detach();
}

/// The tunnels whose helpers are ending, and when they have.
pub struct Ended {
    pub tunnels: Names,
    pub done: gpui_kit::Task<()>,
}

/// Every tunnel through another machine switched off, as `off` does one:
/// Crake is quitting. Still remembered as left on.
pub fn end_all(cx: &mut App) -> Ended {
    let helpers = std::mem::take(&mut cx.default_global::<Running>().0);
    let tunnels = Names(helpers.iter().map(|h| h.tunnel.clone()).collect());
    let commands = cx.global::<crate::Shell>().commands.clone();
    for name in &tunnels.0 {
        #[cfg(unix)]
        cx.default_global::<super::relay::Relays>().end(name);
        commands
            .send_blocking(Command::Disconnect(name.clone()))
            .ok();
    }
    let done = cx.background_executor().spawn(async move {
        for helper in helpers {
            stop(helper.process, helper.events);
        }
    });
    Ended { tunnels, done }
}

/// A helper as `on` starts one, from `command`.
#[cfg(all(test, unix))]
pub fn helper_for_tests(name: &str, command: &mut std::process::Command, cx: &mut App) {
    let Spawned { process, ends } = spawn(command).unwrap();
    let tunnel = Tunnel {
        name: name.into(),
        ..Default::default()
    };
    let started = Started {
        process,
        events: None,
        ends,
    };
    started_or_not(&tunnel, Ok(started), cx);
}

/// The helper ended once craked let go of its link (stopped if it
/// doesn't within a moment), and the client no longer followed. Blocks.
pub fn stop(mut process: Child, events: Option<Child>) {
    if let Some(mut events) = events {
        let _ = events.kill();
        let _ = events.wait();
    }
    let mut left = ENDS_WITHIN;
    while matches!(process.try_wait(), Ok(None)) && !left.is_zero() {
        std::thread::sleep(LOOK_EVERY);
        left = left.saturating_sub(LOOK_EVERY);
    }
    let _ = process.kill();
    let _ = process.wait();
}

/// The helper started where the tunnel's gateway names, its stdin and
/// stdout craked's (and its stderr, for why a link ended). Blocks: the
/// helper's image may be made, or the helper copied over ssh, first.
pub fn launch(
    tunnel: &Tunnel,
    requests: async_channel::Sender<crate::Request>,
) -> Result<Started, String> {
    let cant = |e: std::io::Error| {
        format!(
            "Crake couldn\u{2019}t start its helper on {}: {e}",
            tunnel.gateway
        )
    };
    match Place::read(&tunnel.gateway)? {
        Place::Container(client) => beside(&tunnel.name, &client, requests, cant),
        Place::Ssh(machine) => over_ssh(&machine, cant),
    }
}

/// `docker run -i` with the helper in the client's network, its image
/// made first if it isn't there; `docker events` follows the client's
/// restarts.
fn beside(
    // practices-allow types: the tunnel's name as craked's API carries it
    tunnel: &str,
    client: &Container,
    requests: async_channel::Sender<crate::Request>,
    cant: impl Fn(std::io::Error) -> String,
) -> Result<Started, String> {
    super::image::ensure()?;
    running(&client.name).map_err(&cant)?;
    let mut docker = super::docker();
    docker.args(docker_args(client, &image()));
    let Spawned { mut process, ends } = spawn(&mut docker).map_err(&cant)?;
    let events = match super::restarts::follow(tunnel, &client.name, requests) {
        Ok(events) => events,
        Err(e) => {
            let _ = process.kill();
            let _ = process.wait();
            return Err(cant(e));
        }
    };
    Ok(Started {
        process,
        events: Some(events),
        ends,
    })
}

/// The panel's Start it: the client's container started, shown Starting…
/// meanwhile; Docker's start, heard, does the rest (`restarts`). Not
/// started: Stopped again, and why.
pub fn start_client(
    // practices-allow types: the tunnel's name as craked's API carries it
    tunnel: String,
    cx: &mut App,
) {
    let model = cx.global::<crate::Shell>().model.clone();
    let gateway = model
        .read(cx)
        .tunnels
        .iter()
        .find(|t| t.name == tunnel)
        .map(|t| t.gateway.clone());
    // practices-allow contracts: the tunnel may have gone since the press
    let Some(Ok(Place::Container(client))) = gateway.as_deref().map(Place::read) else {
        return;
    };
    heard_as(&tunnel, machine::Running::Starting, cx);
    if cx.global::<crate::Shell>().demo {
        return;
    }
    cx.spawn(async move |cx| {
        let started = cx
            .background_executor()
            .spawn(async move { running(&client.name) })
            .await;
        if let Err(why) = started {
            cx.update(|cx| {
                heard_as(&tunnel, machine::Running::Stopped, cx);
                model.update(cx, |m, cx| {
                    m.failed = Some((why.to_string(), std::time::Instant::now()));
                    cx.notify();
                });
            });
        }
    })
    .detach();
}

/// The tunnel's container as the app has it now.
fn heard_as(
    // practices-allow types: the tunnel's name as craked's API carries it
    tunnel: &str,
    running: machine::Running,
    cx: &mut App,
) {
    let model = cx.global::<crate::Shell>().model.clone();
    model.update(cx, |m, cx| {
        machine::hear(&mut m.tunnels, tunnel, running);
        cx.notify();
    });
}

/// The client's container running: a stopped one is started (the row
/// in New tunnel says so: \u{201c}Switching the tunnel on starts it.\u{201d}); a
/// running one is left as it is.
fn running(client: &super::ContainerName) -> std::io::Result<()> {
    let done = super::docker()
        .args(["start", &client.0])
        .stdin(Stdio::null())
        .output()?;
    if done.status.success() {
        return Ok(());
    }
    Err(std::io::Error::other(format!(
        "{} didn\u{2019}t start: {}",
        client.0,
        String::from_utf8_lossy(&done.stderr).trim()
    )))
}

/// `ssh -T` to the machine with the helper, copied there first if this
/// version's isn't.
fn over_ssh(machine: &Ssh, cant: impl Fn(std::io::Error) -> String) -> Result<Started, String> {
    let remote = Remote {
        program: std::path::Path::new("ssh"),
        host: &machine.host.0,
    };
    let path = remote.ensure(super::image::helper_for)?;
    let mut ssh = remote.command();
    ssh.args(Remote::helper_args(&path, machine.device.as_ref()));
    let Spawned { process, ends } = spawn(&mut ssh).map_err(cant)?;
    Ok(Started {
        process,
        events: None,
        ends,
    })
}

/// The helper's process running, and craked's ends of it.
struct Spawned {
    process: Child,
    ends: LinkEnds,
}

/// The helper's process started, its stdin and stdout one end of a socketpair; the
/// other end is craked's, and so is the read end of its stderr.
#[cfg(unix)]
fn spawn(command: &mut std::process::Command) -> std::io::Result<Spawned> {
    use std::os::fd::OwnedFd;
    let (craked_end, helper_end) = std::os::unix::net::UnixStream::pair()?;
    let stdin = helper_end.try_clone()?;
    let mut child = command
        .stdin(Stdio::from(OwnedFd::from(stdin)))
        .stdout(Stdio::from(OwnedFd::from(helper_end)))
        .stderr(Stdio::piped())
        .spawn()?;
    let said = child.stderr.take().map(OwnedFd::from);
    let ends = LinkEnds {
        link: craked_end.into(),
        said: said.expect("asked for a pipe"),
    };
    Ok(Spawned {
        process: child,
        ends,
    })
}

/// The helper's process started with three pipes, whose app ends craked takes over.
#[cfg(windows)]
fn spawn(command: &mut std::process::Command) -> std::io::Result<Spawned> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let ends = LinkEnds {
        stdin: child.stdin.take().expect("asked for a pipe").into(),
        stdout: child.stdout.take().expect("asked for a pipe").into(),
        stderr: child.stderr.take().expect("asked for a pipe").into(),
    };
    Ok(Spawned {
        process: child,
        ends,
    })
}
