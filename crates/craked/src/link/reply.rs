//! What craked answers, on Crake's own device, for a host the link's other
//! end couldn't reach: what that host's network would have answered.

use etherparse::{
    Icmpv4Type, Icmpv6Type, IpHeaders, PacketBuilder, PacketBuilderStep, icmpv4, icmpv6,
};

use super::gate::Packet;
use super::syn::{Addresses, Syn};

/// The hop limit of what craked answers.
const HOPS: u8 = 64;
/// What an ICMP notice quotes past the IP header (RFC 792).
const QUOTED: usize = 8;

/// "Connection refused": a RST, acknowledging the SYN (RFC 9293, 3.10.7.1).
pub fn refusal(syn: &Syn) -> Packet {
    let back = back_to_the_app(syn.addresses)
        .tcp(syn.to_port, syn.from_port, 0, 0)
        .rst()
        .ack(syn.sequence_number.wrapping_add(1));
    let mut bytes = Vec::with_capacity(back.size(0));
    back.write(&mut bytes, &[])
        .expect("a bare RST is written to a Vec in full");
    Packet(bytes)
}

/// "No route to host": an ICMP host (ICMPv6 address) unreachable, quoting
/// the SYN's IP header and the start of its TCP header (which is longer).
pub fn unreachable(syn: &Syn) -> Packet {
    let quoted = &syn.packet.0[..syn.header_bytes + QUOTED];
    let mut bytes = Vec::new();
    match syn.addresses {
        Addresses::V4 { from, to } => {
            let notice = Icmpv4Type::DestinationUnreachable(icmpv4::DestUnreachableHeader::Host);
            PacketBuilder::ipv4(to.octets(), from.octets(), HOPS)
                .icmpv4(notice)
                .write(&mut bytes, quoted)
                .expect("a header and 8 bytes are written to a Vec in full");
        }
        Addresses::V6 { from, to } => {
            let notice = Icmpv6Type::DestinationUnreachable(icmpv6::DestUnreachableCode::Address);
            PacketBuilder::ipv6(to.octets(), from.octets(), HOPS)
                .icmpv6(notice)
                .write(&mut bytes, quoted)
                .expect("a header and 8 bytes are written to a Vec in full");
        }
    }
    Packet(bytes)
}

/// An IP header from the host the SYN was for, to the app that sent it.
fn back_to_the_app(addresses: Addresses) -> PacketBuilderStep<IpHeaders> {
    match addresses {
        Addresses::V4 { from, to } => PacketBuilder::ipv4(to.octets(), from.octets(), HOPS),
        Addresses::V6 { from, to } => PacketBuilder::ipv6(to.octets(), from.octets(), HOPS),
    }
}
