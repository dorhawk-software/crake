//! Starting and ending a link tunnel's helper (Unix: the stream crosses to
//! craked as a descriptor, which Windows' loopback port can't carry).

use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::{Child, Command as Process, Stdio};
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

/// A helper this app started: `docker run` as the person.
struct Helper {
    // practices-allow types: the tunnel's name as craked's API carries it
    tunnel: String,
    docker: Child,
}

/// The helpers running.
#[derive(Default)]
struct Running(Vec<Helper>);

impl Global for Running {}

/// A helper just started, and craked's ends of it.
struct Started {
    docker: Child,
    ends: LinkEnds,
}

/// Switched on: the helper's image made if it isn't there, the helper
/// started, and craked given its ends of the link.
pub fn on(tunnel: &Tunnel, cx: &mut App) {
    let tunnel = tunnel.clone();
    cx.spawn(async move |cx| {
        let started = cx
            .background_executor()
            .spawn({
                let tunnel = tunnel.clone();
                async move { super::image::ensure().and_then(|()| start(&tunnel)) }
            })
            .await;
        cx.update(|cx| started_or_not(&tunnel, started, cx))
    })
    .detach();
}

/// The helper running, kept, and craked given its ends; or why not.
fn started_or_not(tunnel: &Tunnel, started: Result<Started, String>, cx: &mut App) {
    match started {
        Ok(Started { docker, ends }) => {
            cx.default_global::<Running>().0.push(Helper {
                tunnel: tunnel.name.clone(),
                docker,
            });
            let commands = cx.global::<crate::Shell>().commands.clone();
            commands
                .send_blocking(Command::OpenLink(tunnel.name.clone(), Arc::new(ends)))
                .ok();
        }
        Err(why) => {
            let model = cx.global::<crate::Shell>().model.clone();
            model.update(cx, |m, cx| {
                m.failed = Some((why, std::time::Instant::now()));
                cx.notify();
            });
        }
    }
}

/// Switched off: craked lets go of the link, and the helper, its stdin
/// closed, ends; one that doesn't is stopped.
pub fn off(name: &str, cx: &mut App) {
    let running = &mut cx.default_global::<Running>().0;
    let Some(at) = running.iter().position(|h| h.tunnel == name) else {
        return;
    };
    let mut docker = running.remove(at).docker;
    cx.background_executor()
        .spawn(async move {
            let mut left = ENDS_WITHIN;
            while matches!(docker.try_wait(), Ok(None)) && !left.is_zero() {
                std::thread::sleep(LOOK_EVERY);
                left = left.saturating_sub(LOOK_EVERY);
            }
            let _ = docker.kill();
            let _ = docker.wait();
        })
        .detach();
}

/// `docker run -i` with the helper, its stdin and stdout one end of a
/// socketpair; the other end is craked's, and so is its stderr, for why
/// a link ended.
fn start(tunnel: &Tunnel) -> Result<Started, String> {
    let place = Place::read(&tunnel.gateway)?;
    let cant = |e: std::io::Error| {
        format!(
            "Crake couldn\u{2019}t start its helper beside {}: {e}",
            tunnel.gateway
        )
    };
    let (craked_end, helper_end) = UnixStream::pair().map_err(cant)?;
    let stdin = helper_end.try_clone().map_err(cant)?;
    let mut docker = Process::new("docker")
        .args(docker_args(&tunnel.name, &place, &image()))
        .stdin(Stdio::from(OwnedFd::from(stdin)))
        .stdout(Stdio::from(OwnedFd::from(helper_end)))
        .stderr(Stdio::piped())
        .spawn()
        .map_err(cant)?;
    let said = docker.stderr.take().map(OwnedFd::from);
    Ok(Started {
        docker,
        ends: LinkEnds {
            link: craked_end.into(),
            said: said.expect("asked for a pipe"),
        },
    })
}
