//! Quitting, and Restart after an update. Other tunnels stay up: craked
//! keeps them. One through another machine runs on the person's own docker
//! or ssh, so it ends with the app, its helper too (until 2026-12-31 both
//! went on by themselves, issue #33), and a restarted Crake switches it on
//! again.

use std::collections::BTreeSet;

use super::*;
use crate::link::start::{Ended, end_all};

/// Tunnels that ended with the app, by name.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Names(pub BTreeSet<String>);

impl Names {
    /// The environment variable that hands them to the Crake Restart
    /// starts, one a line.
    const HANDED_OVER: &str = "CRAKE_SWITCH_ON";

    pub fn handed_over() -> Self {
        let lines = std::env::var(Self::HANDED_OVER).unwrap_or_default();
        Self(lines.lines().map(str::to_owned).collect())
    }

    fn hand_over(&self, crake: &mut std::process::Command) {
        let each = self.0.iter().map(|name| format!("{name}\n"));
        crake.env(Self::HANDED_OVER, each.collect::<String>());
    }
}

/// The tray's Quit, and ⌘Q on a Mac.
pub(crate) fn quit(cx: &mut App) {
    let Ended { done, .. } = end_all(cx);
    cx.spawn(async move |cx| {
        done.await;
        cx.update(|cx| cx.quit());
    })
    .detach();
}

/// Restart: the updated binary is started (told to wait for this one),
/// then this one quits. OpenVPN 3 sessions are taken over again
/// (`watch_openvpn3`).
pub(super) fn restart(cx: &mut App) {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let mut crake = std::process::Command::new(crate::versions::running_exe(exe));
    let Ended { tunnels, done } = end_all(cx);
    crake.env(crate::versions::RESTARTING, "1");
    tunnels.hand_over(&mut crake);
    crate::sys::no_console(&mut crake);
    cx.spawn(async move |cx| {
        done.await;
        let started = crake.spawn().is_ok();
        cx.update(|cx| {
            if started {
                cx.quit();
            } else {
                cx.global_mut::<Shell>().bring_back = tunnels;
                bring_back(cx);
            }
        });
    })
    .detach();
}

/// Restarted: the tunnels that ended with the Crake before are switched on,
/// each once craked says it's off.
pub(crate) fn bring_back(cx: &mut App) {
    let shell = cx.global::<Shell>();
    let (model, requests) = (shell.model.clone(), shell.requests.clone());
    let tunnels = &model.read(cx).tunnels;
    let mut names = shell.bring_back.clone();
    names.0.retain(|name| {
        let mut named = tunnels.iter().filter(|t| t.name == *name);
        let off = named.any(|t| matches!(t.state.as_str(), "off"));
        if off {
            requests
                .send_blocking(Request::Switch(name.clone(), true))
                .ok();
        }
        !off
    });
    cx.global_mut::<Shell>().bring_back = names;
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::link::start::helper_for_tests;

    fn app(cx: &mut gpui_kit::TestAppContext) -> async_channel::Receiver<Command> {
        let (tx, rx) = async_channel::unbounded();
        cx.update(|cx| {
            start(
                cx,
                Setup {
                    model: Model::default(),
                    x11: false,
                    demo: false,
                    connect: Some(Box::new(move |_| tx)),
                    tray: false,
                    single_instance: false,
                    openvpn3: false,
                    autostart: false,
                },
            )
        });
        rx
    }

    /// Quit: craked is told to let go of the tunnel, and the helper, its
    /// link gone, ends by itself (never stopped halfway).
    #[gpui_kit::test]
    fn quitting_ends_a_tunnel_through_another_machine(cx: &mut gpui_kit::TestAppContext) {
        let craked = app(cx);
        let mut helper = std::process::Command::new("cat");
        cx.update(|cx| helper_for_tests("acme", &mut helper, cx));
        let Ok(Command::OpenLink(_, ends)) = craked.try_recv() else {
            panic!("craked got no link");
        };
        cx.update(quit);
        assert!(matches!(craked.try_recv(), Ok(Command::Disconnect(_))));
        // As craked does when it lets go.
        drop(ends);
        let asked = std::time::Instant::now();
        cx.run_until_parked();
        assert!(asked.elapsed() < Duration::from_secs(5), "it was stopped");
        assert!(cx.update(|cx| end_all(cx).tunnels == Names::default()));
    }

    /// Restarted after an update: switched on again, once craked says off.
    #[gpui_kit::test]
    fn a_restarted_crake_brings_it_back(cx: &mut gpui_kit::TestAppContext) {
        let _craked = app(cx);
        cx.update(|cx| {
            let (tx, rx) = async_channel::unbounded();
            let shell = cx.global_mut::<Shell>();
            shell.requests = tx;
            shell.bring_back = Names(BTreeSet::from(["acme".into()]));
            let model = shell.model.clone();
            let mut heard = |off: bool| {
                model.update(cx, |m, _| {
                    m.tunnels = vec![crate::client::Tunnel {
                        name: "acme".into(),
                        state: if off { "off" } else { "connected" }.into(),
                        ..Default::default()
                    }];
                });
                bring_back(cx);
            };
            heard(false);
            assert!(rx.is_empty(), "not off yet");
            heard(true);
            heard(true);
            assert!(matches!(rx.try_recv(), Ok(Request::Switch(_, true))));
            assert!(rx.try_recv().is_err(), "once");
        });
    }
}
