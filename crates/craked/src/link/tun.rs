//! Crake's own device for a tunnel that is another machine, carried by
//! the engine. Linux: a tun device craked names (`crake-<tunnel>`), plain
//! IP packets. macOS: a utun, named by the kernel ("utun7"), each packet
//! after its address family (`frame`). One future holds the device, the
//! engine and the link: when it ends or is dropped, the device's
//! descriptor closes and the kernel removes the device.

use std::fs::File;
use std::io::{Read, Write};

use crake_link::Session;
use tokio::io::unix::AsyncFd;
use tokio::sync::mpsc;

use super::gate::Packet;
use super::relay::{Alive, Device, run};

/// Packets read from the device that the engine hasn't taken yet: past
/// this, reading waits (the app's TCP slows down, as on a busy link).
const WAITING: usize = 256;
/// Room for a utun's header before each packet (macOS).
#[cfg(target_os = "macos")]
const HEADER_ROOM: usize = 4;
#[cfg(not(target_os = "macos"))]
const HEADER_ROOM: usize = 0;

/// The device, open and watched by tokio, and its name.
pub struct Tun {
    pub fd: AsyncFd<File>,
    pub name: String,
}

/// The tun device `name`.
#[cfg(target_os = "linux")]
pub fn open(name: &str) -> std::io::Result<Tun> {
    Ok(Tun {
        fd: crake_os::unix::watch(crake_os::linux::open_tun(name, true)?)?,
        name: name.to_owned(),
    })
}

/// A new utun device: the kernel names it, not `_`.
#[cfg(target_os = "macos")]
pub fn open(_: &str) -> std::io::Result<Tun> {
    let crake_os::macos::Utun { fd, name } = crake_os::macos::open_utun(true)?;
    Ok(Tun {
        fd: crake_os::unix::watch(File::from(fd))?,
        name,
    })
}

/// The engine between the device and the link, until either ends.
pub async fn carry(tun: AsyncFd<File>, session: Session, mtu_bytes: u16, alive: Alive) {
    let (read, from_device) = mpsc::channel(WAITING);
    let (to_device, write) = mpsc::unbounded_channel();
    let engine = run(
        Device {
            read: from_device,
            write: to_device,
            mtu_bytes,
            alive,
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
    let mut buf = vec![0u8; usize::from(mtu_bytes) + HEADER_ROOM];
    loop {
        let mut ready = tun.readable().await?;
        let Ok(got) = ready.try_io(|fd| fd.get_ref().read(&mut buf)) else {
            continue;
        };
        let Some(packet) = unframed(&buf[..got?]) else {
            continue;
        };
        if engine.send(Packet(packet.to_vec())).await.is_err() {
            return Ok(());
        }
    }
}

/// What the engine answers, to the apps.
async fn writing(
    tun: &AsyncFd<File>,
    mut engine: mpsc::UnboundedReceiver<Packet>,
) -> std::io::Result<()> {
    while let Some(Packet(packet)) = engine.recv().await {
        let bytes = framed(packet);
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

/// A packet as the device read it, without what the device put before it.
#[cfg(target_os = "macos")]
// practices-allow types: bytes, as the device writes them
fn unframed(read: &[u8]) -> Option<&[u8]> {
    super::frame::unframe(read)
}

#[cfg(not(target_os = "macos"))]
// practices-allow types: bytes, as the device writes them
fn unframed(read: &[u8]) -> Option<&[u8]> {
    Some(read)
}

/// A packet as the device takes it.
#[cfg(target_os = "macos")]
// practices-allow types: bytes, as the device reads them
fn framed(packet: Vec<u8>) -> Vec<u8> {
    super::frame::frame(&packet)
}

#[cfg(not(target_os = "macos"))]
// practices-allow types: bytes, as the device reads them
fn framed(packet: Vec<u8>) -> Vec<u8> {
    packet
}
