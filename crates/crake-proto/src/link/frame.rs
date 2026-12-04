//! The link's frames: two bytes of length, big-endian, then that many
//! bytes. A message's frame holds it as JSON; a UDP flow's, one datagram.

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{LinkError, Sentence};

/// The longest message a frame may hold: a Hello naming many domains fits.
pub const MAX_MESSAGE: usize = 16 * 1024;

/// The longest datagram a UDP flow carries: what two bytes of length say.
pub const MAX_DATAGRAM: usize = u16::MAX as usize;

/// The bytes before each frame's content.
const LENGTH: usize = 2;

/// A frame, ready to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    // practices-allow types: bytes as they go on the stream; a frame's content is opaque here
    bytes: Vec<u8>,
}

impl Frame {
    /// `content` in a frame. A datagram longer than a frame holds is refused.
    // practices-allow types: bytes as they go on the stream; a frame's content is opaque here
    pub fn of(content: &[u8]) -> Result<Self, LinkError> {
        let len = u16::try_from(content.len()).map_err(|_| LinkError::TooLong {
            bytes: content.len(),
            most_bytes: MAX_DATAGRAM,
        })?;
        let mut bytes = Vec::with_capacity(LENGTH + content.len());
        bytes.extend_from_slice(&len.to_be_bytes());
        bytes.extend_from_slice(content);
        Ok(Self { bytes })
    }

    /// What goes on the stream.
    // practices-allow types: bytes as they go on the stream; a frame's content is opaque here
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// A frame read from the front of a buffer.
#[derive(Debug, PartialEq, Eq)]
pub struct Unframed<'a> {
    pub content: &'a [u8],
    /// How much of the buffer it took, its length included.
    pub used_bytes: usize,
}

/// A message read from the front of a buffer.
#[derive(Debug, PartialEq, Eq)]
pub struct Read<T> {
    pub said: T,
    /// How much of the buffer it took.
    pub used_bytes: usize,
}

/// A message in a frame.
pub fn message<T: Serialize>(said: &T) -> Frame {
    let json = serde_json::to_vec(said).expect("the link's messages are plain data");
    debug_assert!(json.len() <= MAX_MESSAGE, "a message too long to send");
    Frame::of(&json).expect("a message fits a frame")
}

/// The first frame in `buf`; `None` until all of it is there.
/// `most_bytes` is the longest its kind may be.
// practices-allow types: bytes as they go on the stream; a frame's content is opaque here
pub fn unframe(buf: &[u8], most_bytes: usize) -> Result<Option<Unframed<'_>>, LinkError> {
    let Some(head) = buf.first_chunk::<LENGTH>() else {
        return Ok(None);
    };
    let bytes = usize::from(u16::from_be_bytes(*head));
    if bytes > most_bytes {
        return Err(LinkError::TooLong { bytes, most_bytes });
    }
    Ok(buf.get(LENGTH..LENGTH + bytes).map(|content| Unframed {
        content,
        used_bytes: LENGTH + bytes,
    }))
}

/// The first message in `buf`; `None` until all of it is there.
// practices-allow types: bytes as they go on the stream; a frame's content is opaque here
pub fn read_message<T: DeserializeOwned>(buf: &[u8]) -> Result<Option<Read<T>>, LinkError> {
    let Some(frame) = unframe(buf, MAX_MESSAGE)? else {
        return Ok(None);
    };
    Ok(Some(Read {
        said: decode(frame.content)?,
        used_bytes: frame.used_bytes,
    }))
}

/// A message from a frame's content.
// practices-allow types: bytes as they go on the stream; a frame's content is opaque here
pub fn decode<T: DeserializeOwned>(content: &[u8]) -> Result<T, LinkError> {
    serde_json::from_slice(content).map_err(|e| LinkError::NotUnderstood {
        why: Sentence(e.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::super::Open;
    use super::*;

    #[test]
    fn a_frame_waits_for_all_of_itself() {
        let sent = message(&Open::Tcp {
            to: "10.40.1.14:443".parse().unwrap(),
        });
        for cut in 0..sent.bytes().len() {
            assert_eq!(
                read_message::<Open>(&sent.bytes()[..cut]).unwrap(),
                None,
                "{cut} bytes"
            );
        }
        // What follows a frame is left for the next.
        let mut two = sent.bytes().to_vec();
        two.extend_from_slice(Frame::of(b"hi").unwrap().bytes());
        let first = read_message::<Open>(&two).unwrap().unwrap();
        assert_eq!(
            unframe(&two[first.used_bytes..], MAX_DATAGRAM).unwrap(),
            Some(Unframed {
                content: b"hi",
                used_bytes: 4
            })
        );
    }

    #[test]
    fn datagrams_up_to_their_limit_and_no_further() {
        let largest = vec![7u8; MAX_DATAGRAM];
        let framed = Frame::of(&largest).unwrap();
        assert_eq!(
            unframe(framed.bytes(), MAX_DATAGRAM)
                .unwrap()
                .unwrap()
                .content,
            &largest[..]
        );
        assert_eq!(
            Frame::of(&vec![0u8; MAX_DATAGRAM + 1]),
            Err(LinkError::TooLong {
                bytes: MAX_DATAGRAM + 1,
                most_bytes: MAX_DATAGRAM
            })
        );
        assert_eq!(Frame::of(b"").unwrap().bytes(), &[0, 0]);
    }

    #[test]
    fn a_message_longer_than_allowed_is_refused_before_it_is_read() {
        let mut said = u16::try_from(MAX_MESSAGE + 1)
            .unwrap()
            .to_be_bytes()
            .to_vec();
        said.push(b'{');
        let refused = read_message::<Open>(&said).unwrap_err();
        assert_eq!(
            refused,
            LinkError::TooLong {
                bytes: MAX_MESSAGE + 1,
                most_bytes: MAX_MESSAGE
            }
        );
        assert_eq!(
            refused.to_string(),
            format!(
                "The other end sent {} bytes in one piece, more than the {MAX_MESSAGE} it may.",
                MAX_MESSAGE + 1
            )
        );
    }
}
