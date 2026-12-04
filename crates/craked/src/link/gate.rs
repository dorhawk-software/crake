//! The SYN gate. A userspace stack (ipstack) answers a SYN at once, so an
//! app would see "connected" to a host the other machine can't reach. The
//! gate holds each connection's first SYN until the link's other end has
//! tried the host, then lets it through, or answers what that host's
//! network answered: a refusal, an unreachable, or nothing.

use std::collections::HashMap;
use std::net::SocketAddr;

use crake_proto::line::Direct;
use crake_proto::link::Opened;

use super::reply;
use super::syn::Syn;

/// An IP packet as it is on Crake's own device, nothing before it.
#[derive(Debug, Clone, PartialEq, Eq)]
// practices-allow types: a packet's bytes as the device carries them
pub struct Packet(pub Vec<u8>);

/// A TCP connection by its two ends, as the app on this computer sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ends {
    /// The app's end.
    pub from: SocketAddr,
    /// The host it connects to.
    pub to: SocketAddr,
}

/// What to do with a packet from the device.
#[derive(Debug, PartialEq, Eq)]
pub enum Inbound {
    /// On to the stack.
    Pass(Packet),
    /// A new connection's first SYN, held: ask the other end for `to`.
    Ask(Ends),
    /// A SYN sent again while its host is being tried: dropped.
    Held,
}

/// What follows the other end's answer.
#[derive(Debug, PartialEq, Eq)]
pub enum Answered {
    /// The held SYN, on to the stack: the connection goes ahead.
    Release(Packet),
    /// Back to the app, on the device.
    Reply(Packet),
    /// Nothing at all, as from a host that doesn't answer.
    Silence,
}

/// The connections the gate knows.
#[derive(Debug, Default)]
pub struct Gate {
    flows: HashMap<Ends, Flow>,
}

#[derive(Debug)]
enum Flow {
    /// The other end is trying the host; the first SYN waits.
    Asking(Syn),
    /// Let through.
    Open,
}

impl Gate {
    /// A packet the device read.
    pub fn inbound(&mut self, packet: Packet) -> Inbound {
        let syn = match Syn::read(packet) {
            Ok(syn) => syn,
            Err(other) => return Inbound::Pass(other),
        };
        let ends = syn.ends();
        match self.flows.get(&ends) {
            None => {
                self.flows.insert(ends, Flow::Asking(syn));
                Inbound::Ask(ends)
            }
            Some(Flow::Asking(_)) => Inbound::Held,
            Some(Flow::Open) => Inbound::Pass(syn.packet),
        }
    }

    /// The other end's answer for `ends`.
    pub fn answered(&mut self, ends: Ends, opened: &Opened) -> Answered {
        let Some(Flow::Asking(syn)) = self.flows.remove(&ends) else {
            return Answered::Silence;
        };
        match opened {
            Opened::Connected => {
                self.flows.insert(ends, Flow::Open);
                Answered::Release(syn.packet)
            }
            Opened::Not {
                how: Direct::NoAnswer { .. },
            } => Answered::Silence,
            Opened::Not {
                how: Direct::Unreachable,
            } => Answered::Reply(reply::unreachable(&syn)),
            Opened::Not {
                how: Direct::Refused,
            }
            | Opened::Failed { .. } => Answered::Reply(reply::refusal(&syn)),
        }
    }

    /// The connection ended: its next first SYN is asked about again.
    pub fn ended(&mut self, ends: Ends) {
        self.flows.remove(&ends);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use etherparse::{
        Icmpv4Type, Icmpv6Type, PacketBuilder, SlicedPacket, TransportSlice, icmpv4, icmpv6,
    };

    use super::*;

    /// The app's first sequence number.
    const SEQ: u32 = 1000;

    /// An app on this computer connecting to a host over IPv4.
    fn v4() -> Ends {
        Ends {
            from: "10.88.0.2:50000".parse().unwrap(),
            to: "10.40.1.14:443".parse().unwrap(),
        }
    }

    /// The same over IPv6.
    fn v6() -> Ends {
        Ends {
            from: "[fd00::2]:50000".parse().unwrap(),
            to: "[2001:db8::14]:443".parse().unwrap(),
        }
    }

    /// A TCP segment from `from` to `to`: a first SYN, or with ACK set.
    fn segment(e: Ends, ack: bool) -> Packet {
        let mut bytes = Vec::new();
        let ip = match (e.from.ip(), e.to.ip()) {
            (std::net::IpAddr::V4(a), std::net::IpAddr::V4(b)) => {
                PacketBuilder::ipv4(a.octets(), b.octets(), 64)
            }
            (std::net::IpAddr::V6(a), std::net::IpAddr::V6(b)) => {
                PacketBuilder::ipv6(a.octets(), b.octets(), 64)
            }
            _ => unreachable!(),
        };
        let tcp = ip.tcp(e.from.port(), e.to.port(), SEQ, 64240).syn();
        let tcp = if ack { tcp.ack(1) } else { tcp };
        tcp.write(&mut bytes, &[]).unwrap();
        Packet(bytes)
    }

    #[test]
    fn a_first_syn_is_held_and_asked_about_once() {
        let mut gate = Gate::default();
        let e = v4();
        assert_eq!(gate.inbound(segment(e, false)), Inbound::Ask(e));
        // The app sends it again a second later: still held, not asked.
        assert_eq!(gate.inbound(segment(e, false)), Inbound::Held);
        // Anything else goes on, a SYN-ACK included.
        let other = segment(e, true);
        assert_eq!(gate.inbound(other.clone()), Inbound::Pass(other));
        let junk = Packet(vec![0x45, 0]);
        assert_eq!(gate.inbound(junk.clone()), Inbound::Pass(junk));
    }

    #[test]
    fn connected_releases_the_held_syn_and_lets_the_rest_through() {
        let mut gate = Gate::default();
        let e = v4();
        let syn = segment(e, false);
        gate.inbound(syn.clone());
        assert_eq!(
            gate.answered(e, &Opened::Connected),
            Answered::Release(syn.clone())
        );
        assert_eq!(gate.inbound(syn.clone()), Inbound::Pass(syn.clone()));
        // Once it ends, the same ends are asked about again.
        gate.ended(e);
        assert_eq!(gate.inbound(syn), Inbound::Ask(e));
    }

    #[test]
    fn refused_answers_a_reset_that_acknowledges_the_syn() {
        let mut gate = Gate::default();
        let e = v4();
        gate.inbound(segment(e, false));
        let refused = Opened::Not {
            how: Direct::Refused,
        };
        let Answered::Reply(Packet(reset)) = gate.answered(e, &refused) else {
            panic!("no reply");
        };
        let sliced = SlicedPacket::from_ip(&reset).unwrap();
        let Some(TransportSlice::Tcp(tcp)) = sliced.transport else {
            panic!("not TCP");
        };
        assert!(tcp.rst() && tcp.ack() && !tcp.syn());
        assert_eq!(tcp.acknowledgment_number(), SEQ + 1);
        assert_eq!((tcp.source_port(), tcp.destination_port()), (443, 50000));
        // Asked again on the next try.
        assert_eq!(gate.inbound(segment(e, false)), Inbound::Ask(e));
    }

    #[test]
    fn a_helper_that_couldnt_try_is_a_refusal_too() {
        let mut gate = Gate::default();
        let e = v4();
        gate.inbound(segment(e, false));
        let failed = Opened::Failed {
            why: crake_proto::link::Sentence("tun0 is gone".into()),
        };
        assert!(matches!(gate.answered(e, &failed), Answered::Reply(_)));
    }

    #[test]
    fn unreachable_answers_an_icmp_unreachable_quoting_the_syn() {
        let mut gate = Gate::default();
        let unreachable = Opened::Not {
            how: Direct::Unreachable,
        };
        for e in [v4(), v6()] {
            let syn = segment(e, false);
            gate.inbound(syn.clone());
            let Answered::Reply(Packet(notice)) = gate.answered(e, &unreachable) else {
                panic!("no reply");
            };
            let sliced = SlicedPacket::from_ip(&notice).unwrap();
            match sliced.transport {
                Some(TransportSlice::Icmpv4(icmp)) => {
                    assert_eq!(
                        icmp.icmp_type(),
                        Icmpv4Type::DestinationUnreachable(icmpv4::DestUnreachableHeader::Host)
                    );
                    assert_eq!(icmp.payload(), &syn.0[..28]);
                }
                Some(TransportSlice::Icmpv6(icmp)) => {
                    assert_eq!(
                        icmp.icmp_type(),
                        Icmpv6Type::DestinationUnreachable(icmpv6::DestUnreachableCode::Address)
                    );
                    assert_eq!(icmp.payload(), &syn.0[..48]);
                }
                other => panic!("{other:?}"),
            }
        }
    }

    #[test]
    fn no_answer_is_silence_and_the_next_try_is_asked_again() {
        let mut gate = Gate::default();
        let e = v4();
        gate.inbound(segment(e, false));
        let silent = Opened::no_answer(Duration::from_secs(3));
        assert_eq!(gate.answered(e, &silent), Answered::Silence);
        assert_eq!(gate.inbound(segment(e, false)), Inbound::Ask(e));
        // An answer for a flow the gate no longer holds is ignored.
        assert_eq!(
            gate.answered(
                Ends {
                    to: "10.40.9.9:22".parse().unwrap(),
                    ..v4()
                },
                &Opened::Connected
            ),
            Answered::Silence
        );
    }
}
