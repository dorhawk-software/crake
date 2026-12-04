//! What the helper's side said on its way out: docker's stderr (and the
//! helper's own, which docker passes on). A link that ends in trouble
//! says why in docker's words ("No such container: acme-vpn"), not only
//! that it ended.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::task::JoinHandle;

/// How long, once the link ended, docker has to finish saying why: it
/// writes its error, then exits, which ends the stream.
const FINISH_WITHIN: Duration = Duration::from_secs(1);
/// The longest line kept, in characters; the rest is cut.
const LONGEST: usize = 300;

/// The last line said, kept as it comes.
pub struct Said {
    last: Arc<Mutex<Option<String>>>,
    reading: Option<JoinHandle<()>>,
}

impl Said {
    /// Nothing to listen to (a test's link, or a system without one).
    pub fn nothing() -> Self {
        Self {
            last: Arc::default(),
            reading: None,
        }
    }

    /// Listens to `stream` in the background, keeping its last line.
    pub fn listen<R: AsyncRead + Send + Unpin + 'static>(stream: R) -> Self {
        let last: Arc<Mutex<Option<String>>> = Arc::default();
        let keep = Arc::clone(&last);
        let reading = tokio::spawn(async move {
            let mut lines = BufReader::new(stream).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let line = line.trim();
                if !line.is_empty() {
                    *keep.lock().unwrap() = Some(line.chars().take(LONGEST).collect());
                }
            }
        });
        Self {
            last,
            reading: Some(reading),
        }
    }

    /// The sentence saying why a link ended, with the last line said
    /// where it was started (docker's “No such container: acme-vpn.”).
    pub async fn after(self, sentence: String) -> String {
        match self.last().await {
            Some(line) => format!("{sentence} It said: \u{201c}{line}\u{201d}"),
            None => sentence,
        }
    }

    /// The last line, once the stream ended (or after a moment, if it
    /// goes on).
    async fn last(self) -> Option<String> {
        if let Some(reading) = self.reading {
            let _ = tokio::time::timeout(FINISH_WITHIN, reading).await;
        }
        self.last.lock().unwrap().take()
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::AsyncWriteExt;

    use super::*;

    #[tokio::test]
    async fn the_last_line_before_the_end_is_kept() {
        let (mut docker, stream) = tokio::io::duplex(64);
        let said = Said::listen(stream);
        docker
            .write_all(b"Unable to find image\n\ndocker: Error response from daemon: No such container: acme-vpn.\n  \n")
            .await
            .unwrap();
        drop(docker);
        assert_eq!(
            said.last().await.as_deref(),
            Some("docker: Error response from daemon: No such container: acme-vpn.")
        );
    }

    #[tokio::test]
    async fn a_stream_that_goes_on_gives_what_it_said_so_far() {
        let (mut docker, stream) = tokio::io::duplex(64);
        let said = Said::listen(stream);
        docker.write_all(b"still here\n").await.unwrap();
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(said.last().await.as_deref(), Some("still here"));
        drop(docker);
    }

    #[tokio::test]
    async fn why_a_link_ended_ends_with_what_was_said() {
        let (mut docker, stream) = tokio::io::duplex(64);
        let said = Said::listen(stream);
        docker
            .write_all(b"No such container: acme-vpn.\n")
            .await
            .unwrap();
        drop(docker);
        assert_eq!(
            said.after("The link ended.".into()).await,
            "The link ended. It said: \u{201c}No such container: acme-vpn.\u{201d}"
        );
        assert_eq!(
            Said::nothing().after("The link ended.".into()).await,
            "The link ended."
        );
    }

    #[tokio::test]
    async fn silence_is_nothing() {
        assert_eq!(Said::nothing().last().await, None);
        let long = "x".repeat(LONGEST * 2);
        let (mut docker, stream) = tokio::io::duplex(1024);
        let said = Said::listen(stream);
        docker.write_all(long.as_bytes()).await.unwrap();
        drop(docker);
        assert_eq!(said.last().await.map(|l| l.len()), Some(LONGEST));
    }
}
