//! Crake's own device on Linux for a tunnel that is another machine: a tun
//! device craked opens itself, carried by the engine. One future holds the
//! device, the engine and the link: when it ends or is dropped, the device's
//! descriptor closes and the kernel removes the device.

use std::fs::File;
use std::io::{Read, Write};

use crake_link::Session;
use tokio::io::unix::AsyncFd;
use tokio::sync::mpsc;

use super::gate::Packet;
use super::relay::{Device, run};

/// Packets read from the device that the engine hasn't taken yet: past
/// this, reading waits (the app's TCP slows down, as on a busy link).
const WAITING: usize = 256;

/// The tun device `name`, open and watched by tokio.
pub fn open(name: &str) -> std::io::Result<AsyncFd<File>> {
    crake_os::linux::watch(crake_os::linux::open_tun(name, true)?)
}

/// The engine between the device and the link, until either ends.
pub async fn carry(tun: AsyncFd<File>, session: Session, mtu_bytes: u16) {
    let (read, from_device) = mpsc::channel(WAITING);
    let (to_device, write) = mpsc::unbounded_channel();
    let engine = run(
        Device {
            read: from_device,
            write: to_device,
            mtu_bytes,
        },
        session,
    );
    tokio::select! {
        () = engine => {}
        ended = reading(&tun, read, mtu_bytes) => log_end(ended),
        ended = writing(&tun, write) => log_end(ended),
    }
}

fn log_end(ended: std::io::Result<()>) {
    if let Err(e) = ended {
        tracing::warn!("link: Crake's device stopped: {e}");
    }
}

/// Packets apps sent, to the engine.
async fn reading(
    tun: &AsyncFd<File>,
    engine: mpsc::Sender<Packet>,
    mtu_bytes: u16,
) -> std::io::Result<()> {
    let mut buf = vec![0u8; usize::from(mtu_bytes)];
    loop {
        let mut ready = tun.readable().await?;
        let Ok(got) = ready.try_io(|fd| fd.get_ref().read(&mut buf)) else {
            continue;
        };
        let packet = Packet(buf[..got?].to_vec());
        if engine.send(packet).await.is_err() {
            return Ok(());
        }
    }
}

/// What the engine answers, to the apps.
async fn writing(
    tun: &AsyncFd<File>,
    mut engine: mpsc::UnboundedReceiver<Packet>,
) -> std::io::Result<()> {
    while let Some(Packet(bytes)) = engine.recv().await {
        loop {
            let mut ready = tun.writable().await?;
            if let Ok(wrote) = ready.try_io(|fd| fd.get_ref().write(&bytes)) {
                wrote?;
                break;
            }
        }
    }
    Ok(())
}
