//! A link resolved takes for systemd-networkd's for a moment.

use std::future::Future;
use std::time::Duration;

use anyhow::Result;

/// What resolved refuses a call with.
#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.freedesktop.resolve1")]
enum Refusal {
    #[zbus(error)]
    Other(zbus::Error),
    /// It counts the link as networkd's.
    LinkBusy(String),
}

/// How many times a link is asked for again, and how long apart: a second
/// in all.
const TRIES: u32 = 10;
const APART: Duration = Duration::from_millis(100);

/// `call`, made again while the link is busy. A link just made is, between
/// networkd seeing it and saying it isn't its own (Ubuntu 22.04's resolved
/// 249, CI's VM, 2026-12-01: "Link crake-hush is managed."); until then
/// the names kept private waited for the next look, 2 s later.
pub async fn once_free<F>(mut call: impl FnMut() -> F) -> Result<()>
where
    F: Future<Output = Result<()>>,
{
    for _ in 0..TRIES {
        match call().await {
            Err(e) if e.downcast_ref().cloned().is_some_and(is_busy) => {
                tokio::time::sleep(APART).await;
            }
            done => return done,
        }
    }
    call().await
}

fn is_busy(refused: zbus::Error) -> bool {
    matches!(Refusal::from(refused), Refusal::LinkBusy(_))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use anyhow::Context;
    use zbus::DBusError;

    use super::*;

    /// resolved's answer as craked gets it: off the bus, with the call's
    /// name as `within` adds it.
    fn refused(why: &Refusal) -> Result<()> {
        let call = zbus::Message::method_call("/", "SetLinkDomains").build(&())?;
        let answer = why.create_reply(&call.header())?;
        Err(zbus::Error::from(answer)).context("SetLinkDomains")
    }

    fn busy() -> Refusal {
        Refusal::LinkBusy("Link crake-hush is managed.".into())
    }

    #[tokio::test]
    async fn a_link_busy_for_a_moment_is_set_once_free() {
        let calls = Cell::new(0);
        let done = once_free(|| async {
            calls.set(calls.get() + 1);
            if calls.get() < 3 {
                refused(&busy())
            } else {
                Ok(())
            }
        })
        .await;
        assert!(done.is_ok(), "{done:?}");
        assert_eq!(calls.get(), 3);
    }

    #[tokio::test]
    async fn a_link_that_stays_busy_is_said() {
        let calls = Cell::new(0);
        let done = once_free(|| async {
            calls.set(calls.get() + 1);
            refused(&busy())
        })
        .await;
        assert!(done.is_err());
        assert_eq!(calls.get(), TRIES + 1);
    }

    #[tokio::test]
    async fn another_refusal_is_said_at_once() {
        let calls = Cell::new(0);
        let done = once_free(|| async {
            calls.set(calls.get() + 1);
            refused(&Refusal::Other(zbus::Error::Unsupported))
        })
        .await;
        assert!(done.is_err());
        assert_eq!(calls.get(), 1);
    }
}
