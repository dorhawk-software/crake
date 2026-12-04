//! A tunnel through another machine, the app's side
//! (docs/engineering/another-machine.md). craked can't run docker (its
//! service keeps it from Docker's socket), so the app starts the helper,
//! as the person, and hands craked one end of the helper's stdin and
//! stdout (`OpenLink`); craked reads and writes it itself.

#[cfg(unix)]
pub mod image;
#[cfg(unix)]
mod place;
#[cfg(unix)]
mod restarts;
#[cfg(unix)]
pub mod start;
#[cfg(unix)]
mod tar;
#[cfg(unix)]
pub use place::{Place, docker_args, image};
#[cfg(unix)]
pub use start::{off, on};

/// Windows: its loopback port can't carry the stream to craked (slice 6
/// of docs/engineering/another-machine.md); switching on says so.
#[cfg(not(unix))]
pub fn on(_: &crate::client::Tunnel, cx: &mut gpui_kit::App) {
    let model = cx.global::<crate::Shell>().model.clone();
    model.update(cx, |m, cx| {
        m.failed = Some((
            "Tunnels through another machine aren\u{2019}t built for this system yet.".into(),
            std::time::Instant::now(),
        ));
        cx.notify();
    });
}

/// Windows: no helper was started, so none is stopped.
#[cfg(not(unix))]
pub fn off(_: &str, _: &mut gpui_kit::App) {}
