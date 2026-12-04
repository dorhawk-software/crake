//! Starting and ending a link tunnel's helper. Unix: its stdin and stdout
//! are one end of a socketpair, the other crossing to craked as a
//! descriptor; Windows: three pipes, whose handles craked takes over (its
//! loopback port can't carry them).

use std::process::{Child, Stdio};
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::{App, Global};

use super::{Place, docker_args, image};
use crate::client::{Command, LinkEnds, Tunnel};

/// How long a helper has to end by itself once craked let go of the
/// link (its stdin closes, it ends, `--rm` removes its container) before
/// it's stopped.
const ENDS_WITHIN: Duration = Duration::from_secs(10);
/// How often an ending helper is looked at.
const LOOK_EVERY: Duration = Duration::from_millis(200);

/// A helper this app started: `docker run` as the person, and `docker
/// events` following its client's restarts.
struct Helper {
    // practices-allow types: the tunnel's name as craked's API carries it
    tunnel: String,
    docker: Child,
    events: Child,
}

/// The helpers running.
#[derive(Default)]
struct Running(Vec<Helper>);

impl Global for Running {}

/// A helper just started, what follows its client, and craked's ends of
/// it.
pub struct Started {
    pub docker: Child,
    pub events: Child,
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
                async move { super::image::ensure().and_then(|()| launch(&tunnel, requests)) }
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
            docker,
            events,
            ends,
        }) => {
            cx.default_global::<Running>().0.push(Helper {
                tunnel: tunnel.name.clone(),
                docker,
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
    let running = &mut cx.default_global::<Running>().0;
    let Some(at) = running.iter().position(|h| h.tunnel == name) else {
        return;
    };
    let Helper { docker, events, .. } = running.remove(at);
    cx.background_executor()
        .spawn(async move { stop(docker, events) })
        .detach();
}

/// The helper ended once craked let go of its link (stopped if it
/// doesn't within a moment), and the client no longer followed. Blocks.
pub fn stop(mut docker: Child, mut events: Child) {
    let _ = events.kill();
    let _ = events.wait();
    let mut left = ENDS_WITHIN;
    while matches!(docker.try_wait(), Ok(None)) && !left.is_zero() {
        std::thread::sleep(LOOK_EVERY);
        left = left.saturating_sub(LOOK_EVERY);
    }
    let _ = docker.kill();
    let _ = docker.wait();
}

/// `docker run -i` with the helper, its stdin and stdout craked's (and
/// its stderr, for why a link ended). `docker events` follows the
/// client's restarts.
pub fn launch(
    tunnel: &Tunnel,
    requests: async_channel::Sender<crate::Request>,
) -> Result<Started, String> {
    let place = Place::read(&tunnel.gateway)?;
    let cant = |e: std::io::Error| {
        format!(
            "Crake couldn\u{2019}t start its helper beside {}: {e}",
            tunnel.gateway
        )
    };
    let mut docker = super::docker();
    docker.args(docker_args(&tunnel.name, &place, &image()));
    let Spawned { mut docker, ends } = spawn(&mut docker).map_err(cant)?;
    let events = match super::restarts::follow(&tunnel.name, &place, requests) {
        Ok(events) => events,
        Err(e) => {
            let _ = docker.kill();
            let _ = docker.wait();
            return Err(cant(e));
        }
    };
    Ok(Started {
        docker,
        events,
        ends,
    })
}

/// docker running, and craked's ends of it.
struct Spawned {
    docker: Child,
    ends: LinkEnds,
}

/// docker started, its stdin and stdout one end of a socketpair; the
/// other end is craked's, and so is the read end of its stderr.
#[cfg(unix)]
fn spawn(docker: &mut std::process::Command) -> std::io::Result<Spawned> {
    use std::os::fd::OwnedFd;
    let (craked_end, helper_end) = std::os::unix::net::UnixStream::pair()?;
    let stdin = helper_end.try_clone()?;
    let mut child = docker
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
        docker: child,
        ends,
    })
}

/// docker started with three pipes, whose app ends craked takes over.
#[cfg(windows)]
fn spawn(docker: &mut std::process::Command) -> std::io::Result<Spawned> {
    let mut child = docker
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
        docker: child,
        ends,
    })
}
