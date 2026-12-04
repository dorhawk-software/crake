//! The link's frames (`crake_proto::link::frame`) read from and written to
//! a stream.

use crake_proto::link::frame::{self, Frame};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::Error;

/// The two bytes before each frame's content.
const HEAD: usize = 2;

/// The next frame's content, at most `most_bytes` long; `None` when the
/// stream ended between frames.
pub async fn read<R: AsyncRead + Unpin>(
    r: &mut R,
    most_bytes: usize,
    // practices-allow types: a frame's content as it came, opaque here
) -> Result<Option<Vec<u8>>, Error> {
    let mut head = [0u8; HEAD];
    match r.read_exact(&mut head).await {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(Error::Io(e)),
    }
    // The head alone: refused if it says too long, else "not all there yet".
    frame::unframe(&head, most_bytes).map_err(Error::Link)?;
    let mut content = vec![0u8; usize::from(u16::from_be_bytes(head))];
    r.read_exact(&mut content).await.map_err(Error::Io)?;
    Ok(Some(content))
}

/// The next message; `None` when the stream ended before one.
pub async fn read_message<T: DeserializeOwned, R: AsyncRead + Unpin>(
    r: &mut R,
) -> Result<Option<T>, Error> {
    let Some(content) = read(r, frame::MAX_MESSAGE).await? else {
        return Ok(None);
    };
    frame::decode(&content).map(Some).map_err(Error::Link)
}

/// A message, sent at once.
pub async fn write_message<T: Serialize, W: AsyncWrite + Unpin>(
    w: &mut W,
    said: &T,
) -> Result<(), Error> {
    write(w, &frame::message(said)).await
}

/// A frame, sent at once.
pub async fn write<W: AsyncWrite + Unpin>(w: &mut W, framed: &Frame) -> Result<(), Error> {
    w.write_all(framed.bytes()).await.map_err(Error::Io)?;
    w.flush().await.map_err(Error::Io)
}
