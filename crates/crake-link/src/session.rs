//! craked's end: read the helper's Hello and follow the VPN's state, then
//! open a stream per flow.

use std::collections::VecDeque;
use std::task::{Context, Poll};

use crake_proto::link::{Hello, Open, Opened, Vpn};
use futures::future::poll_fn;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::{mpsc, oneshot, watch};
use tokio_util::compat::{Compat, FuturesAsyncReadCompatExt, TokioAsyncReadCompatExt};

use crate::{Error, frames};

/// One flow's stream: after its [`Opened`], the connection's bytes, or its
/// datagrams in frames.
pub type Stream = Compat<yamux::Stream>;

/// An open link, as craked holds it. Dropping it ends the link.
pub struct Session {
    asks: mpsc::UnboundedSender<Ask>,
}

/// A link just started: the session, what the helper said it is, and the
/// VPN's state as it says it (down until it says otherwise; closed when
/// the link ends).
pub struct Started {
    pub session: Session,
    pub hello: Hello,
    pub vpn: watch::Receiver<Vpn>,
}

/// A flow just asked for: how opening it went, and its stream.
pub struct Flow {
    pub opened: Opened,
    pub stream: Stream,
}

/// Someone waiting for a new stream.
type Ask = oneshot::Sender<Result<yamux::Stream, Error>>;

impl Session {
    /// Starts the link over `io` and waits for the helper's Hello; another
    /// version of the link is refused.
    pub async fn start<T>(io: T) -> Result<Started, Error>
    where
        T: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        let link =
            yamux::Connection::new(io.compat(), yamux::Config::default(), yamux::Mode::Client);
        let (asks, asked) = mpsc::unbounded_channel();
        let (first, said) = oneshot::channel();
        tokio::spawn(drive(link, asked, first));
        let mut first = said.await.map_err(|_| Error::NoHello)?.compat();
        let hello: Hello = frames::read_message(&mut first)
            .await?
            .ok_or(Error::NoHello)?;
        hello.agrees().map_err(Error::Link)?;
        let (said, vpn) = watch::channel(Vpn::Down);
        tokio::spawn(async move {
            while let Ok(Some(now)) = frames::read_message::<Vpn, _>(&mut first).await {
                if said.send(now).is_err() {
                    return;
                }
            }
        });
        Ok(Started {
            session: Self { asks },
            hello,
            vpn,
        })
    }

    /// Asks the helper for a flow and waits for its answer.
    pub async fn open(&self, what: Open) -> Result<Flow, Error> {
        let (ask, answer) = oneshot::channel();
        self.asks.send(ask).map_err(|_| Error::Ended)?;
        let mut stream = answer.await.map_err(|_| Error::Ended)??.compat();
        frames::write_message(&mut stream, &what).await?;
        let opened = frames::read_message(&mut stream)
            .await?
            .ok_or(Error::Ended)?;
        Ok(Flow { opened, stream })
    }
}

/// Keeps the link going: new streams for those who ask, the helper's
/// first stream to `first`, until the link or the session ends.
async fn drive<T>(
    mut link: yamux::Connection<T>,
    mut asked: mpsc::UnboundedReceiver<Ask>,
    first: oneshot::Sender<yamux::Stream>,
) where
    T: futures::AsyncRead + futures::AsyncWrite + Unpin,
{
    let mut first = Some(first);
    let mut waiting = VecDeque::new();
    let mut session = true;
    poll_fn(|cx| {
        loop {
            session = session && take_asks(&mut asked, &mut waiting, cx);
            // The session gone, nobody waits: what is queued was given up.
            if !session {
                return link.poll_close(cx).map(drop);
            }
            hand_out(&mut link, &mut waiting, cx);
            match link.poll_next_inbound(cx) {
                // The helper opens only its first, for its Hello.
                Poll::Ready(Some(Ok(stream))) => {
                    if let Some(first) = first.take() {
                        drop(first.send(stream));
                    }
                }
                Poll::Ready(_) => return Poll::Ready(()),
                Poll::Pending => return Poll::Pending,
            }
        }
    })
    .await;
}

/// Queues what was asked; false once the session is gone.
fn take_asks(
    asked: &mut mpsc::UnboundedReceiver<Ask>,
    waiting: &mut VecDeque<Ask>,
    cx: &mut Context<'_>,
) -> bool {
    loop {
        match asked.poll_recv(cx) {
            Poll::Ready(Some(ask)) => waiting.push_back(ask),
            Poll::Ready(None) => return false,
            Poll::Pending => return true,
        }
    }
}

/// A new stream for each who waits, as long as the link makes them.
fn hand_out<T>(link: &mut yamux::Connection<T>, waiting: &mut VecDeque<Ask>, cx: &mut Context<'_>)
where
    T: futures::AsyncRead + futures::AsyncWrite + Unpin,
{
    while let Some(ask) = waiting.pop_front() {
        let Poll::Ready(made) = link.poll_new_outbound(cx) else {
            waiting.push_front(ask);
            return;
        };
        // Whoever asked may have stopped waiting; then the stream goes.
        drop(ask.send(made.map_err(Error::Session)));
    }
}
