//! A connection's first SYN, read once: what the gate keys it by and what an
//! answer to it is built from.

use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};

use etherparse::{IpNumber, IpSlice, TcpSlice};

use super::gate::{Ends, Packet};

/// The two addresses of one IP header: of one family by construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Addresses {
    V4 { from: Ipv4Addr, to: Ipv4Addr },
    V6 { from: Ipv6Addr, to: Ipv6Addr },
}

/// A first SYN (SYN, not ACK) and what was read from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Syn {
    pub packet: Packet,
    pub addresses: Addresses,
    pub from_port: u16,
    pub to_port: u16,
    pub sequence_number: u32,
    /// Its IP header's length; a TCP header of at least 20 bytes follows.
    pub header_bytes: usize,
}

impl Syn {
    /// The packet's first SYN, or the packet back when it is anything else.
    pub fn read(packet: Packet) -> Result<Self, Packet> {
        let Some(read) = Self::parse(&packet) else {
            return Err(packet);
        };
        Ok(Self { packet, ..read })
    }

    fn parse(packet: &Packet) -> Option<Self> {
        let ip = IpSlice::from_slice(&packet.0).ok()?;
        let carried = ip.payload();
        if carried.fragmented || carried.ip_number != IpNumber::TCP {
            return None;
        }
        let tcp = TcpSlice::from_slice(carried.payload).ok()?;
        if !tcp.syn() || tcp.ack() {
            return None;
        }
        let (addresses, header_bytes) = match ip {
            IpSlice::Ipv4(v4) => {
                let header = v4.header();
                let from = header.source_addr();
                let to = header.destination_addr();
                (Addresses::V4 { from, to }, header.slice().len())
            }
            IpSlice::Ipv6(v6) => {
                let header = v6.header();
                let from = header.source_addr();
                let to = header.destination_addr();
                (Addresses::V6 { from, to }, header.slice().len())
            }
        };
        Some(Self {
            packet: Packet(Vec::new()),
            addresses,
            from_port: tcp.source_port(),
            to_port: tcp.destination_port(),
            sequence_number: tcp.sequence_number(),
            header_bytes,
        })
    }

    /// The connection it opens.
    pub fn ends(&self) -> Ends {
        let (from, to) = match self.addresses {
            Addresses::V4 { from, to } => (from.into(), to.into()),
            Addresses::V6 { from, to } => (from.into(), to.into()),
        };
        Ends {
            from: SocketAddr::new(from, self.from_port),
            to: SocketAddr::new(to, self.to_port),
        }
    }
}
