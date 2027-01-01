//! What a check asks of the world: one DNS question, one connection. Tests
//! have a world of their own.

use std::future::Future;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crake_proto::check::{Reached, Said};
use hickory_proto::op::{Message, ResponseCode};
use hickory_proto::rr::RecordType;

use crate::added::Name;
use crate::dns;
use crate::looks::{Looks, Port};
use crate::manager::naming::exchange;

/// Whose DNS servers a question goes to, and the device it leaves by: a
/// tunnel's, or none for the network's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Servers {
    pub device: Option<Device>,
    pub addresses: Vec<IpAddr>,
}

impl From<crate::sys::LinkedServers> for Servers {
    fn from(linked: crate::sys::LinkedServers) -> Self {
        Self {
            device: Some(Device(linked.device)),
            addresses: linked.addresses,
        }
    }
}

/// A network device, by the system's name for it ("utun4").
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Device(pub String);

/// The way a connection takes: a tunnel's (its firewall mark), or whatever
/// an app's would.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Path {
    AsApps,
    Marked(u32),
}

/// What came of something, and how long it took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Timed<T> {
    pub value: T,
    pub took: Duration,
}

pub(super) trait World: Clone + Send + Sync + 'static {
    /// `name`'s addresses, by the first of `servers` to answer in `wait`.
    fn ask(
        &self,
        servers: &Servers,
        name: &Name,
        wait: Duration,
    ) -> impl Future<Output = Timed<Said>> + Send;

    /// One connection, closed as soon as it's answered.
    fn reach(
        &self,
        to: SocketAddr,
        path: Path,
        wait: Duration,
    ) -> impl Future<Output = Timed<Reached>> + Send;
}

/// The real one: its packets are known as a look's (`Looks`).
#[derive(Clone)]
pub(super) struct Net(pub Arc<Looks>);

/// The servers asked lately, the one that answered last first: the order
/// an app's question finds.
static ORDER: crate::dns_ask::Order = crate::dns_ask::Order::new();

impl World for Net {
    async fn ask(&self, servers: &Servers, name: &Name, wait: Duration) -> Timed<Said> {
        let one = |qtype| self.records(servers, name, qtype, wait);
        let (v4, v6) = tokio::join!(one(RecordType::A), one(RecordType::AAAA));
        both(v4, v6)
    }

    async fn reach(&self, to: SocketAddr, path: Path, wait: Duration) -> Timed<Reached> {
        let started = Instant::now();
        let connected = tokio::time::timeout(wait, self.connect(to, path)).await;
        let value = match connected {
            Ok(Ok(())) => Reached::Answers,
            Ok(Err(e)) => why_not(&e),
            Err(_) => Reached::Silent,
        };
        let took = started.elapsed();
        Timed { value, took }
    }
}

impl Net {
    async fn records(
        &self,
        servers: &Servers,
        name: &Name,
        qtype: RecordType,
        wait: Duration,
    ) -> Timed<Option<Message>> {
        let started = Instant::now();
        let next = crate::dns_ask::NEXT_AFTER;
        let value = crate::dns_ask::first_answer(&ORDER, &servers.addresses, next, |server| {
            let (looks, name) = (Arc::clone(&self.0), name.clone());
            let device = servers.device.clone();
            async move {
                let reply = ask_one(&looks, server, device, &name, (qtype, wait)).await;
                match reply {
                    None => crate::dns_ask::Said::Nothing,
                    Some(reply) if refused(reply.metadata.response_code) => {
                        crate::dns_ask::Said::Refused(reply)
                    }
                    Some(reply) => crate::dns_ask::Said::Answer(reply),
                }
            }
        })
        .await;
        let took = started.elapsed();
        Timed { value, took }
    }

    async fn connect(&self, to: SocketAddr, path: Path) -> std::io::Result<()> {
        let sock = if to.is_ipv4() {
            tokio::net::TcpSocket::new_v4()
        } else {
            tokio::net::TcpSocket::new_v6()
        }?;
        if let Path::Marked(mark) = path {
            crate::sys::mark(&sock, mark)?;
        }
        sock.bind(any(to.ip()))?;
        self.0.leaves_from(Port(sock.local_addr()?.port()));
        sock.connect(to).await.map(drop)
    }
}

/// Any address of `of`'s family, any port.
fn any(of: IpAddr) -> SocketAddr {
    let any: IpAddr = if of.is_ipv4() {
        Ipv4Addr::UNSPECIFIED.into()
    } else {
        Ipv6Addr::UNSPECIFIED.into()
    };
    SocketAddr::new(any, 0)
}

async fn ask_one(
    looks: &Looks,
    server: IpAddr,
    device: Option<Device>,
    name: &Name,
    (qtype, wait): (RecordType, Duration),
) -> Option<Message> {
    let sock = tokio::net::UdpSocket::bind(any(server)).await.ok()?;
    let port = sock.local_addr().ok()?.port();
    looks.leaves_from(Port(port));
    if let Some(Device(device)) = device {
        crate::sys::bind_device(&sock, &device).ok()?;
    }
    sock.connect(crate::sys::dns_socket(server, dns::PORT))
        .await
        .ok()?;
    let query = dns::query(port, name.as_str(), qtype);
    // practices-allow types: a DNS message, as it goes on the wire
    let answer = |reply: &[u8]| dns::parse_reply(reply, port, name.as_str());
    exchange(&sock, &query, answer, wait).await
}

fn refused(code: ResponseCode) -> bool {
    matches!(code, ResponseCode::Refused | ResponseCode::ServFail)
}

/// A name's IPv4 and IPv6 answers together. With an address, it took as
/// long as the first family that has one.
fn both(v4: Timed<Option<Message>>, v6: Timed<Option<Message>>) -> Timed<Said> {
    let addresses = |reply: &Option<Message>| reply.as_ref().map(dns::records).unwrap_or_default();
    let found = [addresses(&v4.value), addresses(&v6.value)];
    let longest = v4.took.max(v6.took);
    let took = match found.each_ref().map(Vec::is_empty) {
        [false, _] => v4.took,
        [true, false] => v6.took,
        [true, true] => longest,
    };
    let value = match found.concat() {
        found if !found.is_empty() => Said::Addresses(found),
        _ => {
            let reply = v4.value.or(v6.value);
            reply.map_or(Said::Silent, |r| nothing(r.metadata.response_code))
        }
    };
    Timed { value, took }
}

/// What a reply without an address says.
fn nothing(code: ResponseCode) -> Said {
    match code {
        ResponseCode::NXDomain => Said::NoSuchName,
        ResponseCode::NoError => Said::NoAddress,
        _ => Said::Refused,
    }
}

fn why_not(e: &std::io::Error) -> Reached {
    use std::io::ErrorKind;
    match e.kind() {
        ErrorKind::ConnectionRefused | ErrorKind::ConnectionReset => Reached::Refused,
        ErrorKind::HostUnreachable | ErrorKind::NetworkUnreachable => Reached::Unreachable,
        _ => Reached::Silent,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAIT: Duration = Duration::from_secs(3);

    fn reply(code: ResponseCode) -> Message {
        let query = dns::query(7, "git.acme.internal", RecordType::A);
        let mut reply = Message::from_vec(&query).unwrap();
        reply.metadata.response_code = code;
        reply
    }

    fn timed(value: Option<Message>, took: Duration) -> Timed<Option<Message>> {
        Timed { value, took }
    }

    #[test]
    fn two_families_make_one_answer() {
        let at = "10.40.3.21".parse::<Ipv4Addr>().unwrap();
        let found = Message::from_vec(&dns::tests::response("git.acme.internal", &[at])).unwrap();
        // A DNS that never answers the IPv6 question: the name still took 31 ms.
        let said = both(
            timed(Some(found), Duration::from_millis(31)),
            timed(None, WAIT),
        );
        assert_eq!(said.value, Said::Addresses(vec![at.into()]));
        assert_eq!(said.took, Duration::from_millis(31));
        let without = |code| {
            let first = timed(Some(reply(code)), Duration::from_millis(5));
            both(first, timed(None, WAIT))
        };
        assert_eq!(without(ResponseCode::NXDomain).value, Said::NoSuchName);
        assert_eq!(without(ResponseCode::NoError).value, Said::NoAddress);
        assert_eq!(without(ResponseCode::ServFail).value, Said::Refused);
        assert_eq!(without(ResponseCode::ServFail).took, WAIT);
        let silent = both(timed(None, WAIT), timed(None, WAIT));
        assert_eq!(silent.value, Said::Silent);
    }

    /// The real world: what answers, what refuses, and the port it left
    /// from known as a look's.
    #[tokio::test]
    async fn a_connection_is_a_look() {
        let looks = Arc::new(Looks::default());
        let world = Net(Arc::clone(&looks));
        let host = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = host.local_addr().unwrap();
        let (reached, accepted) = tokio::join!(world.reach(at, Path::AsApps, WAIT), host.accept());
        assert_eq!(reached.value, Reached::Answers);
        assert!(looks.left_from(Port(accepted.unwrap().1.port())));
        drop(host);
        let reached = world.reach(at, Path::AsApps, WAIT).await;
        assert_eq!(reached.value, Reached::Refused);
    }
}
