//! A utun's packets (macOS): each starts with its address family, 4 bytes
//! in network order; the engine reads and writes plain IP packets.

/// The header before each packet.
const HEADER_BYTES: usize = 4;
/// macOS's address families (sys/socket.h), as the utun writes them:
/// not the build system's, which a test on Linux would read.
const INET: u32 = 2;
const INET6: u32 = 30;
/// An IP packet's version, in the first byte's high half.
const VERSION_SHIFT: u8 = 4;
const IPV6: u8 = 6;

/// The packet after its header; nothing if the header isn't whole.
// practices-allow types: bytes, as the utun writes them
pub fn unframe(framed: &[u8]) -> Option<&[u8]> {
    framed.get(HEADER_BYTES..)
}

/// The packet with the header its version asks for.
// practices-allow types: bytes, as the utun reads them
pub fn frame(packet: &[u8]) -> Vec<u8> {
    let family = match packet.first().map(|b| b >> VERSION_SHIFT) {
        Some(IPV6) => INET6,
        _ => INET,
    };
    let mut framed = family.to_be_bytes().to_vec();
    framed.extend_from_slice(packet);
    framed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_family_gets_its_own_header_and_loses_it_again() {
        let v4 = [0x45, 0, 0, 20];
        let v6 = [0x60, 0, 0, 0];
        assert_eq!(frame(&v4), [0, 0, 0, 2, 0x45, 0, 0, 20]);
        assert_eq!(frame(&v6), [0, 0, 0, 30, 0x60, 0, 0, 0]);
        assert_eq!(unframe(&frame(&v6)), Some(&v6[..]));
        assert_eq!(unframe(&[0, 0, 2]), None);
    }
}
