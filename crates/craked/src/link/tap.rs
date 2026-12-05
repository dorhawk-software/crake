//! Crake's own device on Windows for a tunnel that is another machine: a
//! tap-windows6 adapter, `crake-<tunnel>`, made with tapctl as openconnect's
//! is (`sys/windows/adapters.rs`), in TUN mode (crake-os's `tap`), carried
//! by the engine. The driver's calls wait, so one thread reads and another
//! writes; when the engine ends they're stopped and the adapter removed.

use std::net::Ipv4Addr;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crake_link::Session;
use crake_os::windows::tap::{Event, Tap};
use tokio::sync::mpsc;

use super::gate::Packet;
use super::relay::{Alive, Device, run};

/// Packets read from the adapter that the engine hasn't taken yet.
const WAITING: usize = 256;
/// How long the threads have to stop once asked.
const STOP_WITHIN: Duration = Duration::from_secs(1);
/// How often a read still waiting is cancelled again while stopping.
const CANCEL_EVERY: Duration = Duration::from_millis(10);

/// The adapter, open, and its name.
pub struct Tun {
    pub fd: Arc<Tap>,
    pub name: String,
}

/// The adapter `name`, made (tapctl beside `openvpn`) and opened in TUN
/// mode with `address`.
pub async fn open(openvpn: &Path, name: &str, address: Ipv4Addr) -> anyhow::Result<Tun> {
    crate::sys::adapters::make(openvpn, name, crate::sys::adapters::Driver::Tap).await?;
    Ok(Tun {
        fd: Arc::new(Tap::open(name, address)?),
        name: name.to_owned(),
    })
}

/// The adapter `name` goes.
pub async fn close(openvpn: &Path, name: &str) {
    crate::sys::adapters::remove(openvpn, name).await;
}

/// The engine between the adapter and the link, until either ends.
pub async fn carry(tap: Arc<Tap>, session: Session, mtu_bytes: u16, alive: Alive) {
    let (read, from_device) = mpsc::channel(WAITING);
    let (to_device, write) = mpsc::unbounded_channel();
    // Dropped after the engine (declared before it): the engine's ends
    // close first, which ends the writing thread.
    let _threads = Threads::start(tap, read, write, mtu_bytes);
    let engine = run(
        Device {
            read: from_device,
            write: to_device,
            mtu_bytes,
            alive,
        },
        session,
    );
    engine.await;
}

/// The reading and the writing thread, stopped when dropped.
struct Threads {
    tap: Arc<Tap>,
    stopping: Arc<AtomicBool>,
    reading: Option<JoinHandle<()>>,
    writing: Option<JoinHandle<()>>,
}

impl Threads {
    fn start(
        tap: Arc<Tap>,
        engine: mpsc::Sender<Packet>,
        answers: mpsc::UnboundedReceiver<Packet>,
        mtu_bytes: u16,
    ) -> Self {
        let stopping = Arc::new(AtomicBool::new(false));
        let reading = {
            let (tap, stopping) = (Arc::clone(&tap), Arc::clone(&stopping));
            std::thread::spawn(move || reading(&tap, &stopping, &engine, mtu_bytes))
        };
        let writing = {
            let tap = Arc::clone(&tap);
            std::thread::spawn(move || writing(&tap, answers))
        };
        Self {
            tap,
            stopping,
            reading: Some(reading),
            writing: Some(writing),
        }
    }
}

impl Drop for Threads {
    fn drop(&mut self) {
        self.stopping.store(true, Ordering::SeqCst);
        let asked = Instant::now();
        // A read begun just after a cancel waits again: cancelled until
        // the thread is gone.
        while self.reading.as_ref().is_some_and(|r| !r.is_finished())
            && asked.elapsed() < STOP_WITHIN
        {
            self.tap.cancel();
            std::thread::sleep(CANCEL_EVERY);
        }
        for thread in [self.reading.take(), self.writing.take()]
            .into_iter()
            .flatten()
        {
            if thread.is_finished() {
                let _ = thread.join();
            }
        }
    }
}

/// Packets apps sent, to the engine.
fn reading(tap: &Tap, stopping: &AtomicBool, engine: &mpsc::Sender<Packet>, mtu_bytes: u16) {
    let Ok(event) = Event::new() else {
        tracing::warn!("link: no event to read Crake's adapter with");
        return;
    };
    let mut buf = vec![0u8; usize::from(mtu_bytes)];
    while !stopping.load(Ordering::SeqCst) {
        let got = match tap.read(&event, &mut buf) {
            Ok(got) => got,
            Err(e) => {
                if !stopping.load(Ordering::SeqCst) {
                    tracing::warn!("link: Crake's adapter stopped: {e}");
                }
                return;
            }
        };
        if engine.blocking_send(Packet(buf[..got].to_vec())).is_err() {
            return;
        }
    }
}

/// What the engine answers, to the apps.
fn writing(tap: &Tap, mut answers: mpsc::UnboundedReceiver<Packet>) {
    let Ok(event) = Event::new() else {
        tracing::warn!("link: no event to write to Crake's adapter with");
        return;
    };
    while let Some(Packet(packet)) = answers.blocking_recv() {
        if let Err(e) = tap.write(&event, &packet) {
            tracing::warn!("link: Crake's adapter took no more: {e}");
            return;
        }
    }
}
