//! The engine: packets from Crake's own device, through the gate, into a
//! userspace stack (ipstack), whose connections are carried over the link
//! to the other machine; what comes back goes out on the device.

use std::collections::HashMap;
use std::sync::Arc;

use crake_link::frames;
use crake_link::{Flow, Session, Stream};
use crake_proto::link::frame::{Frame, MAX_DATAGRAM};
use crake_proto::link::{Open, Opened, Sentence};
use ipstack::{IpStack, IpStackConfig, IpStackStream, IpStackTcpStream, IpStackUdpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;

use super::closing::Closing;
use super::gate::{Answered, Ends, Gate, Inbound, Packet};
use super::pipe::Pipe;

/// Crake's own device, as the engine sees it.
pub struct Device {
    /// What the device read: packets apps on this computer sent.
    pub read: mpsc::Receiver<Packet>,
    /// What the device is to write, to those apps.
    pub write: mpsc::UnboundedSender<Packet>,
    /// Its MTU: no packet either way is longer.
    pub mtu_bytes: u16,
}

/// The other end's answer about a held SYN.
struct Answer {
    ends: Ends,
    flow: Result<Flow, crake_link::Error>,
}

/// The engine's state, owned by its loop.
struct Engine {
    session: Arc<Session>,
    gate: Gate,
    /// Streams the other end opened, until the stack accepts their SYN.
    opened: HashMap<Ends, Stream>,
    to_stack: mpsc::UnboundedSender<Packet>,
    to_device: mpsc::UnboundedSender<Packet>,
    answer: mpsc::UnboundedSender<Answer>,
    end: mpsc::UnboundedSender<Ends>,
}

/// Runs until the device or the link ends.
pub async fn run(mut device: Device, session: Session) {
    let (to_stack, from_gate) = mpsc::unbounded_channel();
    let mut config = IpStackConfig::default();
    config.mtu_unchecked(device.mtu_bytes);
    let pipe = Pipe {
        from_gate,
        to_device: device.write.clone(),
    };
    let mut stack = IpStack::new(config, pipe);
    let (answer, mut answers) = mpsc::unbounded_channel();
    let (end, mut ended) = mpsc::unbounded_channel();
    let mut engine = Engine {
        session: Arc::new(session),
        gate: Gate::default(),
        opened: HashMap::new(),
        to_stack,
        to_device: device.write,
        answer,
        end,
    };
    loop {
        tokio::select! {
            packet = device.read.recv() => {
                let Some(packet) = packet else { return };
                engine.inbound(packet);
            }
            Some(answer) = answers.recv() => engine.answered(answer),
            Some(ends) = ended.recv() => engine.gate.ended(ends),
            accepted = stack.accept() => {
                let Ok(stream) = accepted else { return };
                engine.accepted(stream);
            }
        }
    }
}

impl Engine {
    /// A packet an app sent.
    fn inbound(&mut self, packet: Packet) {
        match self.gate.inbound(packet) {
            Inbound::Pass(packet) => drop(self.to_stack.send(packet)),
            Inbound::Ask(ends) => ask(&self.session, ends, &self.answer),
            Inbound::Held => {}
        }
    }

    /// The other end tried a held SYN's host.
    fn answered(&mut self, Answer { ends, flow }: Answer) {
        let said = match flow {
            Ok(Flow {
                opened: Opened::Connected,
                stream,
            }) => {
                self.opened.insert(ends, stream);
                Opened::Connected
            }
            Ok(flow) => flow.opened,
            Err(e) => Opened::Failed {
                why: Sentence(e.to_string()),
            },
        };
        match self.gate.answered(ends, &said) {
            Answered::Release(syn) => drop(self.to_stack.send(syn)),
            Answered::Reply(packet) => drop(self.to_device.send(packet)),
            Answered::Silence => {}
        }
    }

    /// A connection or a UDP flow the stack accepted.
    fn accepted(&mut self, stream: IpStackStream) {
        match stream {
            IpStackStream::Tcp(tcp) => carry_tcp(tcp, &mut self.opened, &self.end),
            IpStackStream::Udp(udp) => {
                drop(tokio::spawn(carry_udp(Arc::clone(&self.session), udp)))
            }
            // Neither TCP nor UDP: the link carries only those.
            IpStackStream::UnknownTransport(_) | IpStackStream::UnknownNetwork(_) => {}
        }
    }
}

/// Asks the other end to try the host; the answer comes back to the loop.
fn ask(session: &Arc<Session>, ends: Ends, answer: &mpsc::UnboundedSender<Answer>) {
    let session = Arc::clone(session);
    let answer = answer.clone();
    tokio::spawn(async move {
        let flow = session.open(Open::Tcp { to: ends.to }).await;
        // The loop gone, the engine is ending.
        drop(answer.send(Answer { ends, flow }));
    });
}

/// Joins a connection the stack accepted to the stream the gate opened for
/// it; when it ends, the gate hears so.
fn carry_tcp(
    tcp: IpStackTcpStream,
    opened: &mut HashMap<Ends, Stream>,
    end: &mpsc::UnboundedSender<Ends>,
) {
    let ends = Ends {
        from: tcp.local_addr(),
        to: tcp.peer_addr(),
    };
    // Only a SYN the gate released makes a connection; one it didn't is
    // dropped with the stack's stream.
    let Some(mut link) = opened.remove(&ends) else {
        return;
    };
    let end = end.clone();
    let mut tcp = Closing::new(tcp);
    tokio::spawn(async move {
        if let Err(e) = tokio::io::copy_bidirectional(&mut tcp, &mut link).await {
            tracing::debug!("link: {} ended: {e}", ends.to);
        }
        // The loop gone, the engine is ending; nobody to tell.
        let _ = end.send(ends);
    });
}

/// Carries one UDP flow: each datagram in a frame, both ways, until the
/// stack's flow times out or the other end closes it.
async fn carry_udp(session: Arc<Session>, udp: IpStackUdpStream) {
    let to = udp.peer_addr();
    let link = match session.open(Open::Udp { to }).await {
        Ok(Flow {
            opened: Opened::Connected,
            stream,
        }) => stream,
        Ok(Flow { opened, .. }) => {
            return tracing::debug!("link: UDP to {to}: {opened:?}");
        }
        Err(e) => return tracing::debug!("link: UDP to {to}: {e}"),
    };
    // The session is needed only to open the flow: kept, it would keep the
    // link (and the helper on the other machine) up after the engine ends,
    // until this flow times out (until 2026-12-05).
    drop(session);
    // practices-allow types: tokio's split hands its two halves over as a pair
    let (mut from_link, mut to_link) = tokio::io::split(link);
    // practices-allow types: tokio's split hands its two halves over as a pair
    let (mut from_app, mut to_app) = tokio::io::split(udp);
    let out = async {
        let mut buf = vec![0u8; MAX_DATAGRAM];
        loop {
            let got = from_app.read(&mut buf).await?;
            if got == 0 {
                return Ok(());
            }
            let framed = Frame::of(&buf[..got]).map_err(std::io::Error::other)?;
            frames::write(&mut to_link, &framed)
                .await
                .map_err(std::io::Error::other)?;
        }
    };
    let back = async {
        while let Some(datagram) = frames::read(&mut from_link, MAX_DATAGRAM)
            .await
            .map_err(std::io::Error::other)?
        {
            to_app.write_all(&datagram).await?;
        }
        Ok::<(), std::io::Error>(())
    };
    let ended: std::io::Result<()> = tokio::select! {
        done = out => done,
        done = back => done,
    };
    if let Err(e) = ended {
        tracing::debug!("link: UDP to {to} ended: {e}");
    }
}
