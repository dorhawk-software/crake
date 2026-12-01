//! What the engines say that tells nobody anything: left out of the log.

/// Drops Fortinet's heartbeats from openconnect's output.
#[derive(Default)]
pub(super) struct Chatter {
    /// An unexpected packet, until its bytes say what it was.
    waiting_line: Option<String>,
    /// The bytes being listed are a heartbeat's.
    heartbeat: bool,
}

/// What a line of openconnect's is, as far as a heartbeat goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Line {
    /// A packet that isn't PPP's: its bytes follow, sixteen on a line.
    Unexpected,
    /// A heartbeat's first bytes.
    Heartbeat,
    /// Bytes of any packet.
    Bytes,
    Other,
}

impl Line {
    fn of(line: &str) -> Self {
        // practices-allow types: openconnect's output is text, told apart here only
        if line.starts_with("Unexpected pre-PPP packet header") {
            return Self::Unexpected;
        }
        // practices-allow types: openconnect's output is text, told apart here only
        if !line.starts_with("< 00") {
            return Self::Other;
        }
        if line.contains("GFtype.heartbe") {
            return Self::Heartbeat;
        }
        Self::Bytes
    }
}

impl Chatter {
    /// The lines to pass on, now that this one is in: an unexpected packet
    /// waits for its first bytes. A Fortinet gateway sends a heartbeat
    /// every three seconds, three lines each (a tester, 2026-12-01: the
    /// report had little else).
    pub(super) fn pass(&mut self, line: String) -> impl Iterator<Item = String> {
        let kind = Line::of(&line);
        self.heartbeat = match kind {
            Line::Heartbeat => self.waiting_line.take().is_some() || self.heartbeat,
            Line::Bytes => self.heartbeat,
            Line::Unexpected | Line::Other => false,
        };
        if self.heartbeat {
            return None.into_iter().chain(None);
        }
        let before = self.waiting_line.take();
        if kind == Line::Unexpected {
            self.waiting_line = Some(line);
            return before.into_iter().chain(None);
        }
        before.into_iter().chain(Some(line))
    }

    /// What was still waiting when the output ended.
    pub(super) fn rest(self) -> Option<String> {
        self.waiting_line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is left of openconnect's output.
    fn left(text: &str) -> String {
        let mut chatter = Chatter::default();
        let mut out = String::new();
        for line in text.lines() {
            out.extend(chatter.pass(line.to_owned()).map(|l| l + "\n"));
        }
        out.extend(chatter.rest().map(|l| l + "\n"));
        out
    }

    /// A Fortinet gateway's heartbeats over DTLS, as openconnect 9.21 lists
    /// them, are left out; the lines around them stay.
    #[test]
    fn a_fortinet_heartbeat_is_left_out() {
        let said = "DTLS connected\n\
            Unexpected pre-PPP packet header for encap 5.\n\
            < 0000:  00 13 47 46 74 79 70 65  00 68 65 61 72 74 62 65  |..GFtype.heartbe|\n\
            < 0010:  61 74 00                                          |at.|\n\
            Unexpected pre-PPP packet header for encap 5.\n\
            < 0000:  00 13 47 46 74 79 70 65  00 68 65 61 72 74 62 65  |..GFtype.heartbe|\n\
            < 0010:  61 74 00                                          |at.|\n\
            DTLS Dead Peer Detection detected dead peer!";
        assert_eq!(
            left(said),
            "DTLS connected\nDTLS Dead Peer Detection detected dead peer!\n"
        );
    }

    /// Any other unexpected packet is listed whole, also as the last thing
    /// said.
    #[test]
    fn another_unexpected_packet_stays() {
        let said = "Unexpected pre-PPP packet header for encap 5.\n\
            < 0000:  00 13 47 46 74 79 70 65  00 63 6c 74 68 65 6c 6c  |..GFtype.clthell|\n\
            < 0010:  6f 00                                             |o.|\n\
            Unexpected pre-PPP packet header for encap 5.\n\
            Unexpected pre-PPP packet header for encap 5.\n";
        assert_eq!(left(said), said);
    }
}
