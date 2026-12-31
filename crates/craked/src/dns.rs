//! Reading DNS answers that come back from a tunnel's DNS servers, spotting
//! public answers that say a name doesn't exist, and deciding which names
//! belong to a tunnel.

use std::net::{IpAddr, Ipv4Addr};

use hickory_proto::op::{Message, MessageType, Query, ResponseCode};
use hickory_proto::rr::{DNSClass, RData, RecordType};

use crate::added::Name;
use crate::packet;

/// DNS's port.
pub const PORT: u16 = 53;
/// The fixed header every message starts with (RFC 1035 4.1.1).
pub const HEADER: usize = 12;
/// Big enough for any message read over UDP (EDNS asks for at most 1232).
pub const BUFFER: usize = 4096;
/// The header's fields after the ID (RFC 1035 4.1.1): a byte of flags (QR,
/// opcode, AA, TC, RD), a byte of codes (RA, Z, RCODE), then how many
/// questions, answers, authority and additional records.
pub const FLAGS: usize = 2;
pub const CODES: usize = 3;
pub const QUESTIONS: usize = 4;
pub const ANSWERS_LOW_BYTE: usize = 7;
pub const RECORD_COUNTS: std::ops::Range<usize> = 6..12;
/// In FLAGS: a response; what a reply keeps of a question's (opcode, RD).
pub const QR: u8 = 0x80;
pub const OPCODE_AND_RD: u8 = 0x79;
/// In CODES: recursion available; the response code.
pub const RA: u8 = 0x80;
pub const RCODE: u8 = 0x0f;
pub const REFUSED: u8 = 5;
/// NXDOMAIN: the name doesn't exist.
pub const NO_SUCH_NAME: u8 = 3;
/// "No such name": a response code.
pub const NXDOMAIN: u8 = 3;
/// After a question's name (ending in a zero byte): its type and class.
pub const QUESTION_FIELDS: usize = 4;
/// How an answer names the question's name: a pointer to it, right after
/// the header.
pub const NAME_POINTER: [u8; 2] = [0xc0, HEADER as u8];
/// Over TCP each message comes after its two-byte length (RFC 1035 4.2.2).
const TCP_LENGTH: usize = size_of::<u16>();
/// A name's limits (RFC 1035 2.3.4): each label, the whole name in text.
const MAX_LABEL: usize = 63;
const MAX_NAME: usize = 253;
/// EDNS (RFC 6891): an OPT record (type 41, root name) offering answers up to
/// 1232 bytes over UDP (the DNS flag day's size), no flags, no options: its
/// TTL's four bytes and RDLENGTH's two are all zero.
const EDNS_OPT: u16 = 41;
const EDNS_UDP_SIZE: u16 = 1232;
const EDNS_ZEROS: usize = 6;
/// Room for a typical question with its OPT record.
const QUERY_CAPACITY: usize = 64;
/// A registrable domain is two labels ("acme.example"), three under a
/// country's own second level ("acme.co.uk").
const REGISTRABLE: usize = 2;
const REGISTRABLE_UNDER_COUNTRY_SLD: usize = 3;
/// Carrier-grade NAT's shared addresses, 100.64.0.0/10 (RFC 6598).
const CARRIER_NAT: Ipv4Addr = Ipv4Addr::new(100, 64, 0, 0);
const CARRIER_NAT_BITS: u32 = 10;

/// One DNS answer: the name asked for and the addresses it resolved to
/// (IPv4 from A records, IPv6 from AAAA).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// Lower case, no trailing dot.
    pub name: String,
    pub addrs: Vec<IpAddr>,
}

/// An IP packet carrying a DNS response, as NFQUEUE hands it over: a
/// tunnel DNS server's answer, over UDP, or over TCP when one segment
/// carries the whole message; from a server reached over IPv4 or IPv6.
pub fn parse_packet(packet: &[u8]) -> Option<Answer> {
    parse_message(
        dns_payload(packet)
            .or_else(|| tcp_dns_payload(packet))
            .or_else(|| dns_payload6(packet))?,
    )
}

/// The DNS message in an IPv4 TCP segment from port 53, when the segment
/// carries exactly one whole message (its two-byte length first). A message
/// spread over several segments isn't read; probing still sees the
/// connection that follows.
pub fn tcp_dns_payload(packet: &[u8]) -> Option<&[u8]> {
    tcp_dns(packet::V4::parse(packet, packet::TCP)?.payload_to_total()?)
}

fn tcp_dns(tcp: &[u8]) -> Option<&[u8]> {
    if tcp.len() < packet::TCP_MIN || packet::source_port(tcp)? != PORT {
        return None;
    }
    let data = packet::tcp_data(tcp)?;
    let len = usize::from(u16::from_be_bytes([*data.first()?, *data.get(1)?]));
    (data.len() == TCP_LENGTH + len).then(|| &data[TCP_LENGTH..])
}

/// The DNS message inside an IPv4 UDP packet from port 53.
pub fn dns_payload(packet: &[u8]) -> Option<&[u8]> {
    udp_dns(packet::V4::parse(packet, packet::UDP)?.payload()?)
}

fn udp_dns(udp: &[u8]) -> Option<&[u8]> {
    if udp.len() < packet::UDP_HEADER || packet::source_port(udp)? != PORT {
        return None;
    }
    Some(&udp[packet::UDP_HEADER..])
}

/// The DNS message in an IPv6 packet from port 53, over UDP or in one TCP
/// segment.
fn dns_payload6(packet: &[u8]) -> Option<&[u8]> {
    match packet::V6::parse(packet, packet::UDP) {
        Some(ip) => udp_dns(ip.payload()?),
        None => tcp_dns(packet::V6::parse(packet, packet::TCP)?.payload()?),
    }
}

/// A DNS response message. Every A record in the answer section counts, so a
/// CNAME chain ends at the right address.
pub fn parse_message(payload: &[u8]) -> Option<Answer> {
    let msg = Message::from_vec(payload).ok()?;
    if msg.metadata.message_type != MessageType::Response
        || msg.metadata.response_code != ResponseCode::NoError
    {
        return None;
    }
    let name = normalize(&msg.queries.first()?.name.to_ascii());
    Some(Answer {
        name,
        addrs: records(&msg),
    })
}

/// Every A and AAAA record in the answer, so a CNAME chain ends at the right
/// addresses whatever their family.
pub fn records(msg: &Message) -> Vec<IpAddr> {
    msg.answers
        .iter()
        .filter_map(|r| match &r.data {
            RData::A(a) => Some(IpAddr::V4(a.0)),
            RData::AAAA(a) => Some(IpAddr::V6(a.0)),
            _ => None,
        })
        .collect()
}

/// Only the IPv4 (A) records: the split-horizon and public-failure rescue work
/// on private IPv4 addresses.
pub fn a_records(msg: &Message) -> Vec<Ipv4Addr> {
    msg.answers
        .iter()
        .filter_map(|r| match &r.data {
            RData::A(a) => Some(a.0),
            _ => None,
        })
        .collect()
}

/// A public answer saying a name doesn't exist (NXDOMAIN), for an A or AAAA
/// question. Only these are worth asking a tunnel about.
#[derive(Debug, Clone)]
pub struct Failure {
    pub id: u16,
    /// Lower case, no trailing dot.
    pub name: String,
    pub qtype: RecordType,
    query: Query,
}

impl Failure {
    // practices-allow types: DNS wire response including the question
    pub fn servfail(&self) -> Option<Vec<u8>> {
        crate::hush::reply_code(&query(self.id, &self.name, self.qtype), 2)
    }
}

pub fn public_failure(payload: &[u8]) -> Option<Failure> {
    let msg = Message::from_vec(payload).ok()?;
    if msg.metadata.response_code != ResponseCode::NXDomain {
        return None;
    }
    question(&msg, &[RecordType::A, RecordType::AAAA])
}

/// A reply that says only that this server won't or can't answer (REFUSED,
/// SERVFAIL): not that the name doesn't exist.
// practices-allow types: a DNS message as it came
pub fn refuses(payload: &[u8]) -> bool {
    Message::from_vec(payload).is_ok_and(|m| {
        matches!(
            m.metadata.response_code,
            ResponseCode::Refused | ResponseCode::ServFail
        )
    })
}

/// A public answer with addresses (A or AAAA): the question, and what it
/// said. Names under an organisation's domain may have a private address
/// too (split-horizon DNS), which only the tunnel's DNS knows.
pub fn public_answer(payload: &[u8]) -> Option<(Failure, Vec<IpAddr>)> {
    let msg = Message::from_vec(payload).ok()?;
    if msg.metadata.response_code != ResponseCode::NoError {
        return None;
    }
    let addrs = records(&msg);
    Some((question(&msg, &[RecordType::A, RecordType::AAAA])?, addrs))
}

/// A response that says where a name is: its addresses, or the records
/// that may carry some (HTTPS, SVCB).
pub struct Where {
    pub question: Failure,
    message: Message,
}

impl Where {
    // practices-allow types: a DNS message as it came
    pub fn parse(payload: &[u8]) -> Option<Self> {
        let message = Message::from_vec(payload).ok()?;
        let types = [
            RecordType::A,
            RecordType::AAAA,
            RecordType::HTTPS,
            RecordType::SVCB,
        ];
        let question = question(&message, &types)?;
        Some(Self { question, message })
    }

    /// The response with nothing in it: the name has no such record.
    // practices-allow types: a DNS message as it goes out
    pub fn without_records(mut self) -> Option<Vec<u8>> {
        self.message.metadata.response_code = ResponseCode::NoError;
        self.message.answers.clear();
        self.message.to_vec().ok()
    }
}

/// The single question of a response, if it is one a tunnel could answer.
fn question(msg: &Message, types: &[RecordType]) -> Option<Failure> {
    if msg.metadata.message_type != MessageType::Response || msg.queries.len() != 1 {
        return None;
    }
    let query = msg.queries[0].clone();
    if !types.contains(&query.query_type) || query.query_class != DNSClass::IN {
        return None;
    }
    let name = normalize(&query.name.to_ascii());
    // Local and reverse names are never a tunnel's business; single labels
    // aren't sent to unicast DNS anyway.
    if !name.contains('.') || name.ends_with(".local") || name.ends_with(".arpa") {
        return None;
    }
    Some(Failure {
        id: msg.metadata.id,
        name,
        qtype: query.query_type,
        query,
    })
}

/// A question, or its answer, about a short name: one label ("expert", as
/// in https://expert/), A or AAAA. With no search domain to complete it,
/// the system asks it as it is; a tunnel's DNS may know it under one of its
/// domains.
pub fn short_question(payload: &[u8]) -> Option<Failure> {
    let msg = Message::from_vec(payload).ok()?;
    if msg.queries.len() != 1 {
        return None;
    }
    let query = msg.queries[0].clone();
    if ![RecordType::A, RecordType::AAAA].contains(&query.query_type)
        || query.query_class != DNSClass::IN
    {
        return None;
    }
    let name = normalize(&query.name.to_ascii());
    // Linux: resolved asks it under the hush link's search domain;
    // Windows, under the tunnel adapter's suffix or the system's own.
    let name = std::iter::once(SHORT_SUFFIX.to_owned())
        .chain(system_suffixes())
        .find_map(|suffix| name.strip_suffix(&format!(".{suffix}")).map(str::to_owned))
        .unwrap_or(name);
    short_name(&name).then_some(Failure {
        id: msg.metadata.id,
        name,
        qtype: query.query_type,
        query,
    })
}

/// One label a host may be called by (letters, digits, hyphens inside),
/// and not one a network answers for itself: a browser's proxy
/// auto-detection hung on a company's `wpad` (2026-10-14).
pub fn short_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_LABEL
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !NOT_SHORT_NAMES.contains(&name)
}

/// The system's own DNS suffixes (Windows: its adapters', Crake's left
/// out), which Windows completes a name of one label with before asking:
/// "git" comes as git.<suffix>, and to craked's server with Crake's root
/// rule. Unlike the tunnel adapter's `SHORT_SUFFIX`, which Windows took
/// 11 s to over a minute after the tunnel was up (CI, 2026-11-04), these
/// are used at once. A short name is offered only once public DNS has
/// said git.<suffix> doesn't exist. Empty on Linux and macOS.
static SYSTEM_SUFFIXES: std::sync::RwLock<Vec<String>> = std::sync::RwLock::new(Vec::new());

/// The system's own DNS suffixes, as `set_system_suffixes` last said.
fn system_suffixes() -> Vec<String> {
    SYSTEM_SUFFIXES
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

/// Windows: the system's own DNS suffixes now (see `SYSTEM_SUFFIXES`).
pub fn set_system_suffixes(suffixes: Vec<String>) {
    let suffixes = suffixes
        .iter()
        .map(|s| normalize(s))
        .filter(|s| !s.is_empty())
        .collect();
    *SYSTEM_SUFFIXES
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = suffixes;
}

/// Linux: the hush link's search domain, so resolved asks craked about a
/// short name ("expert" as expert.crake.internal); no name under it is
/// ever anyone else's (`.internal` is for private use), and none goes
/// further than craked.
pub const SHORT_SUFFIX: &str = "crake.internal";

/// Short names never completed with a tunnel's domain: proxy
/// auto-detection, IPv6 over IPv4 (ISATAP), this computer.
const NOT_SHORT_NAMES: [&str; 3] = ["wpad", "isatap", "localhost"];

/// A public answer with no address in it: "no such name", or "no such
/// record" (a short name that is also a top-level domain, as "expert" is,
/// has no address of its own).
pub fn no_address(payload: &[u8]) -> bool {
    Message::from_vec(payload).is_ok_and(|msg| {
        msg.metadata.message_type == MessageType::Response
            && matches!(
                msg.metadata.response_code,
                ResponseCode::NoError | ResponseCode::NXDomain
            )
            && records(&msg).is_empty()
    })
}

/// The answer to a short name's question: it is `full` (a CNAME, so the
/// system takes the records that follow), then what the tunnel's DNS said
/// `full` is.
pub fn short_answer(short: &Failure, full: &str, mut reply: Message) -> Option<Vec<u8>> {
    let target = hickory_proto::rr::Name::from_ascii(format!("{full}.")).ok()?;
    let ttl = reply
        .answers
        .iter()
        .map(|r| r.ttl)
        .min()
        .unwrap_or(SHORT_TTL);
    let alias = hickory_proto::rr::Record::from_rdata(
        short.query.name.clone(),
        ttl,
        RData::CNAME(hickory_proto::rr::rdata::CNAME(target)),
    );
    reply.answers.insert(0, alias);
    rewrite(short, reply)
}

/// How long a short name's answer is kept when the tunnel's answer has
/// no records to take it from (seconds).
const SHORT_TTL: u32 = 60;

/// A recursive question for `name`, with EDNS (1232 bytes).
pub fn query(id: u16, name: &str, qtype: RecordType) -> Vec<u8> {
    let mut m = Vec::with_capacity(QUERY_CAPACITY);
    m.extend_from_slice(&id.to_be_bytes());
    // Recursion desired; one question, one additional record (the OPT).
    m.extend_from_slice(&[0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 1]);
    for label in name.split('.').filter(|l| !l.is_empty()) {
        let label = &label.as_bytes()[..label.len().min(MAX_LABEL)];
        m.push(label.len() as u8);
        m.extend_from_slice(label);
    }
    m.push(0);
    m.extend_from_slice(&u16::from(qtype).to_be_bytes());
    m.extend_from_slice(&u16::from(DNSClass::IN).to_be_bytes());
    m.push(0); // the OPT record's name: the root
    m.extend_from_slice(&EDNS_OPT.to_be_bytes());
    m.extend_from_slice(&EDNS_UDP_SIZE.to_be_bytes());
    m.extend_from_slice(&[0; EDNS_ZEROS]);
    m
}

/// A tunnel DNS server's reply to [`query`], if it is one.
pub fn parse_reply(bytes: &[u8], id: u16, name: &str) -> Option<Message> {
    let msg = Message::from_vec(bytes).ok()?;
    let ok = msg.metadata.id == id
        && msg.metadata.message_type == MessageType::Response
        && msg
            .queries
            .first()
            .is_some_and(|q| normalize(&q.name.to_ascii()) == name);
    ok.then_some(msg)
}

/// The tunnel's reply, dressed as the answer to the original public question.
pub fn rewrite(failure: &Failure, mut reply: Message) -> Option<Vec<u8>> {
    reply.metadata.id = failure.id;
    reply.queries = vec![failure.query.clone()];
    reply.to_vec().ok()
}

/// The same answer, kept by the system no longer than `max`: its records'
/// TTLs cut to it. None when none is longer. A public answer craked will
/// check again soon mustn't outlive that in the system's cache (a public
/// CNAME kept 3 hours on a colleague's Mac, 2026-12-08).
// practices-allow types: a DNS message as the wire carries it
pub fn capped(payload: &[u8], max: std::time::Duration) -> Option<Vec<u8>> {
    let mut msg = Message::from_vec(payload).ok()?;
    let max = u32::try_from(max.as_secs()).unwrap_or(u32::MAX);
    let mut cut = false;
    for record in msg.answers.iter_mut().filter(|r| r.ttl > max) {
        record.ttl = max;
        cut = true;
    }
    cut.then(|| msg.to_vec().ok()).flatten()
}

/// The same packet with a different DNS message: lengths and the IPv4 header
/// checksum fixed, the (optional) UDP checksum cleared.
pub fn replace_payload(packet: &[u8], dns: &[u8]) -> Option<Vec<u8>> {
    if let Some(ip) = packet::V4::parse(packet, packet::UDP) {
        dns_payload(packet)?;
        return packet::with_udp_data(ip, dns);
    }
    let ip = packet::V6::parse(packet, packet::UDP)?;
    udp_dns(ip.payload()?)?;
    packet::with_udp_data6(ip, dns)
}

/// The DNS message in a public answer (UDP from port 53), from a server
/// reached over IPv4 or IPv6: what the rescue reads and may replace.
pub fn public_payload(packet: &[u8]) -> Option<&[u8]> {
    dns_payload(packet).or_else(|| udp_dns(packet::V6::parse(packet, packet::UDP)?.payload()?))
}

/// The organisation's own domain, from its gateway's name:
/// "vpn.acme.example" → "acme.example", "vpn.acme.co.uk" → "acme.co.uk". None for an
/// address.
pub fn organisation(gateway: &str) -> Option<String> {
    let host = gateway
        .split_once("://")
        .map_or(gateway, |(_, rest)| rest)
        .split(['/', ':'])
        .next()?;
    let host = normalize(host);
    if host.parse::<Ipv4Addr>().is_ok() || !valid_domain(&host) {
        return None;
    }
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < REGISTRABLE {
        return None;
    }
    // "co.uk", "com.au", "ac.jp": a second level that belongs to the country.
    let country_sld = labels.len() >= REGISTRABLE_UNDER_COUNTRY_SLD
        && labels[labels.len() - 1].len() == 2 // a country code
        && ["co", "com", "net", "org", "gov", "ac", "edu", "or", "ne"]
            .contains(&labels[labels.len() - 2]);
    let keep = if country_sld {
        REGISTRABLE_UNDER_COUNTRY_SLD
    } else {
        REGISTRABLE
    };
    Some(labels[labels.len() - keep..].join("."))
}

/// A domain many organisations' names are under ("com", "co.uk"): a host
/// right under it is an organisation's whole domain.
pub fn shared_by_many(domain: &Name) -> bool {
    let host = format!("host.{domain}");
    organisation(&host) == Some(host)
}

/// An address only reachable inside some network: RFC 1918 or carrier-grade NAT.
/// A private address: RFC 1918 and carrier NAT for IPv4, unique local
/// (fc00::/7) for IPv6.
pub fn is_private(a: impl Into<IpAddr>) -> bool {
    match a.into() {
        IpAddr::V4(a) => {
            let shift = Ipv4Addr::BITS - CARRIER_NAT_BITS;
            a.is_private() || u32::from(a) >> shift == u32::from(CARRIER_NAT) >> shift
        }
        IpAddr::V6(a) => a.is_unique_local(),
    }
}

pub fn normalize(name: &str) -> String {
    name.trim().trim_end_matches('.').to_ascii_lowercase()
}

/// `git.acme.internal` is in `acme.internal`; `notacme.internal` is not.
pub fn in_domains(name: &str, domains: &[String]) -> bool {
    domains.iter().any(|d| {
        let d = normalize(d);
        !d.is_empty() && (name == d || name.ends_with(&format!(".{d}")))
    })
}

/// A domain we're willing to hand to systemd-resolved.
pub fn valid_domain(d: &str) -> bool {
    let d = normalize(d);
    !d.is_empty()
        && d.len() <= MAX_NAME
        && d.split('.').all(|l| {
            !l.is_empty()
                && l.len() <= MAX_LABEL
                && l.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
}

#[cfg(test)]
pub(crate) mod tests {

    #[test]
    fn the_organisation_is_the_gateways_own_domain() {
        assert_eq!(
            organisation("vpn.acme.example").as_deref(),
            Some("acme.example")
        );
        assert_eq!(
            organisation("https://vpn.acme.co.uk/staff").as_deref(),
            Some("acme.co.uk")
        );
        assert_eq!(
            organisation("vpn.example.com:8443").as_deref(),
            Some("example.com")
        );
        assert_eq!(organisation("192.0.2.1"), None);
        assert!(is_private("10.40.9.30".parse::<Ipv4Addr>().unwrap()));
        assert!(is_private("100.64.1.1".parse::<Ipv4Addr>().unwrap()));
        assert!(!is_private("198.51.100.32".parse::<Ipv4Addr>().unwrap()));
        assert!(is_private("fd40:1::10".parse::<IpAddr>().unwrap()));
        assert!(!is_private("2001:db8::1".parse::<IpAddr>().unwrap()));
    }

    use super::*;

    use hickory_proto::op::OpCode;
    use hickory_proto::rr::{Name, Record};

    /// The test's answers come from DNS on 10.40.0.2 to an app on
    /// 10.40.255.7, with this ID and TTL.
    const ID: u16 = 0x1234;
    const TTL: u32 = 60;
    const SERVER: Ipv4Addr = Ipv4Addr::new(10, 40, 0, 2);
    const APP: Ipv4Addr = Ipv4Addr::new(10, 40, 255, 7);
    const APP_PORT: u16 = 54321;

    /// A response to a `qtype` question for `name`: `code`, these records.
    fn message(name: &str, qtype: RecordType, code: ResponseCode, records: Vec<RData>) -> Vec<u8> {
        let name = Name::from_ascii(name).unwrap();
        let mut m = Message::response(ID, OpCode::Query);
        m.metadata.recursion_desired = true;
        m.metadata.recursion_available = true;
        m.metadata.response_code = code;
        m.add_query(Query::query(name.clone(), qtype));
        for rdata in records {
            m.add_answer(Record::from_rdata(name.clone(), TTL, rdata));
        }
        m.to_vec().unwrap()
    }

    #[test]
    fn a_public_answer_is_kept_no_longer_than_craked_waits() {
        let target = Name::from_ascii("ea.proxy.example.net.").unwrap();
        let answer = message(
            "ea.intranet.acme.example",
            RecordType::A,
            ResponseCode::NoError,
            vec![
                RData::CNAME(hickory_proto::rr::rdata::CNAME(target)),
                RData::A(Ipv4Addr::new(203, 0, 113, 77).into()),
            ],
        );
        let short = std::time::Duration::from_secs(u64::from(TTL / 2));
        let cut = Message::from_vec(&capped(&answer, short).unwrap()).unwrap();
        assert_eq!(cut.metadata.id, ID);
        assert_eq!(
            cut.answers.iter().map(|r| r.ttl).collect::<Vec<_>>(),
            [TTL / 2, TTL / 2],
            "the CNAME and the address both"
        );
        let long = std::time::Duration::from_secs(u64::from(TTL * 5));
        assert_eq!(capped(&answer, long), None, "already shorter");
    }

    #[test]
    fn a_refusal_says_nothing_about_the_name() {
        let says = |code| refuses(&message("claude.example", RecordType::A, code, vec![]));
        assert!(says(ResponseCode::Refused) && says(ResponseCode::ServFail));
        assert!(!says(ResponseCode::NXDomain) && !says(ResponseCode::NoError));
    }

    /// A response with A records.
    pub fn response(name: &str, addrs: &[Ipv4Addr]) -> Vec<u8> {
        let records = addrs.iter().map(|a| RData::A((*a).into())).collect();
        message(name, RecordType::A, ResponseCode::NoError, records)
    }

    /// A response with AAAA records.
    pub fn response_aaaa(name: &str, addrs: &[std::net::Ipv6Addr]) -> Vec<u8> {
        let records = addrs.iter().map(|a| RData::AAAA((*a).into())).collect();
        message(name, RecordType::AAAA, ResponseCode::NoError, records)
    }

    /// "No such name", for an A question.
    fn nxdomain(name: &str) -> Vec<u8> {
        message(name, RecordType::A, ResponseCode::NXDomain, Vec::new())
    }

    /// An IPv4 packet from the DNS server to the app carrying `segment`.
    fn ipv4(protocol: u8, segment: &[u8]) -> Vec<u8> {
        const VERSION_AND_LENGTH: u8 = 0x45; // IPv4, a 20-byte header
        const HOPS: u8 = 64;
        let mut p = vec![
            VERSION_AND_LENGTH,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            HOPS,
            protocol,
            0,
            0,
        ];
        p.extend_from_slice(&SERVER.octets());
        p.extend_from_slice(&APP.octets());
        p.extend_from_slice(segment);
        let total = u16::try_from(p.len()).unwrap();
        p[2..4].copy_from_slice(&total.to_be_bytes());
        p
    }

    pub fn udp_packet(sport: u16, payload: &[u8]) -> Vec<u8> {
        let mut udp = Vec::new();
        udp.extend_from_slice(&sport.to_be_bytes());
        udp.extend_from_slice(&APP_PORT.to_be_bytes());
        udp.extend_from_slice(&[0; 4]); // length and checksum: not read
        udp.extend_from_slice(payload);
        ipv4(packet::UDP, &udp)
    }

    fn tcp_packet(sport: u16, data: &[u8]) -> Vec<u8> {
        const SEQUENCE: u32 = 1;
        const ACKNOWLEDGED: u32 = 1;
        const FIVE_WORDS: u8 = 0x50; // the header's length: no options
        const PSH_ACK: u8 = 0x18;
        let mut tcp = Vec::new();
        tcp.extend_from_slice(&sport.to_be_bytes());
        tcp.extend_from_slice(&APP_PORT.to_be_bytes());
        tcp.extend_from_slice(&SEQUENCE.to_be_bytes());
        tcp.extend_from_slice(&ACKNOWLEDGED.to_be_bytes());
        tcp.extend_from_slice(&[FIVE_WORDS, PSH_ACK]);
        tcp.extend_from_slice(&u16::MAX.to_be_bytes()); // window
        tcp.extend_from_slice(&[0; 4]); // checksum and urgent pointer
        tcp.extend_from_slice(data);
        ipv4(packet::TCP, &tcp)
    }

    #[test]
    fn reads_whole_answers_over_tcp() {
        let ip: Ipv4Addr = "10.33.7.7".parse().unwrap();
        let msg = response("git.acme.internal", &[ip]);
        let mut whole = (msg.len() as u16).to_be_bytes().to_vec();
        whole.extend_from_slice(&msg);
        let a = parse_packet(&tcp_packet(53, &whole)).unwrap();
        assert_eq!(
            (a.name.as_str(), a.addrs),
            ("git.acme.internal", vec![IpAddr::V4(ip)])
        );
        // Half a message (the rest in the next segment), another port, no data.
        assert!(parse_packet(&tcp_packet(53, &whole[..whole.len() - 4])).is_none());
        assert!(parse_packet(&tcp_packet(5353, &whole)).is_none());
        assert!(parse_packet(&tcp_packet(53, &[])).is_none());
        // Never taken for UDP, which the public-DNS rescue rewrites.
        assert!(dns_payload(&tcp_packet(53, &whole)).is_none());
    }

    /// The same segment from a DNS server reached over IPv6.
    fn ipv6(protocol: u8, segment: &[u8]) -> Vec<u8> {
        let mut p = vec![0x60, 0, 0, 0];
        p.extend_from_slice(&u16::try_from(segment.len()).unwrap().to_be_bytes());
        p.extend_from_slice(&[protocol, 64]);
        p.extend_from_slice(&"fd40::53".parse::<std::net::Ipv6Addr>().unwrap().octets());
        p.extend_from_slice(&"fd40:ff::7".parse::<std::net::Ipv6Addr>().unwrap().octets());
        p.extend_from_slice(segment);
        p
    }

    #[test]
    fn reads_answers_from_a_server_reached_over_ipv6() {
        let ip: Ipv4Addr = "10.33.7.7".parse().unwrap();
        let msg = response("git.acme.internal", &[ip]);
        let udp = &udp_packet(53, &msg)[packet::IPV4_MIN..];
        let a = parse_packet(&ipv6(packet::UDP, udp)).unwrap();
        assert_eq!(a.addrs, vec![IpAddr::V4(ip)]);
        let mut whole = (msg.len() as u16).to_be_bytes().to_vec();
        whole.extend_from_slice(&msg);
        let tcp = &tcp_packet(53, &whole)[packet::IPV4_MIN..];
        assert!(parse_packet(&ipv6(packet::TCP, tcp)).is_some());
        let other = &udp_packet(5353, &msg)[packet::IPV4_MIN..];
        assert!(parse_packet(&ipv6(packet::UDP, other)).is_none());
        // The public-DNS rescue reads and rewrites IPv6 answers too, with
        // the checksum IPv6 requires.
        let held = ipv6(packet::UDP, udp);
        assert_eq!(public_payload(&held), Some(&msg[..]));
        let other = response("git.acme.internal", &["10.33.8.8".parse().unwrap()]);
        let out = replace_payload(&held, &other).unwrap();
        assert_eq!(public_payload(&out), Some(&other[..]));
        let mut pseudo = out[8..40].to_vec();
        pseudo.extend_from_slice(&((out.len() - 40) as u32).to_be_bytes());
        pseudo.extend_from_slice(&[0, 0, 0, packet::UDP]);
        pseudo.extend_from_slice(&out[40..]);
        assert_eq!(packet::checksum(&pseudo), 0, "a valid UDP checksum");
        assert_eq!(
            usize::from(u16::from_be_bytes([out[4], out[5]])),
            out.len() - 40
        );
    }

    #[test]
    fn reads_a_records() {
        let ip: Ipv4Addr = "10.33.7.7".parse().unwrap();
        let a = parse_packet(&udp_packet(53, &response("Git.Acme.Internal", &[ip]))).unwrap();
        assert_eq!(a.name, "git.acme.internal");
        assert_eq!(a.addrs, vec![IpAddr::V4(ip)]);
        assert!(parse_packet(&udp_packet(5353, &response("x.y", &[ip]))).is_none());
        assert!(parse_packet(b"garbage").is_none());
        assert!(parse_message(&nxdomain("nope.acme.internal")).is_none());
    }

    #[test]
    fn reads_aaaa_records() {
        let v6: std::net::Ipv6Addr = "fd00:dead:beef::7".parse().unwrap();
        let a = parse_packet(&udp_packet(53, &response_aaaa("git.acme.internal", &[v6]))).unwrap();
        assert_eq!(a.name, "git.acme.internal");
        assert_eq!(a.addrs, vec![IpAddr::V6(v6)]);
        // records() takes both families; a_records() only IPv4.
        let msg = Message::from_vec(&response_aaaa("x.acme.internal", &[v6])).unwrap();
        assert_eq!(records(&msg), vec![IpAddr::V6(v6)]);
        assert!(a_records(&msg).is_empty());
    }

    #[test]
    fn spots_public_failures_and_rewrites_them() {
        let f = public_failure(&nxdomain("db.example.cloud")).unwrap();
        assert_eq!(
            (f.id, f.name.as_str(), f.qtype),
            (ID, "db.example.cloud", RecordType::A)
        );
        // Successes, local and single-label names are not failures to rescue.
        assert!(public_failure(&response("db.example.cloud", &[])).is_none());
        assert!(public_failure(&nxdomain("printer.local")).is_none());
        assert!(public_failure(&nxdomain("intranet")).is_none());

        let ip: Ipv4Addr = "10.58.70.119".parse().unwrap();
        let mut tunnel = response("db.example.cloud", &[ip]);
        tunnel[0] = 0x77; // the tunnel query had its own ID
        tunnel[1] = 0x77;
        let reply = parse_reply(&tunnel, 0x7777, "db.example.cloud").unwrap();
        assert_eq!(a_records(&reply), vec![ip]);
        assert!(parse_reply(&tunnel, 0x1111, "db.example.cloud").is_none());
        assert!(parse_reply(&tunnel, 0x7777, "other.example.cloud").is_none());

        let dns = rewrite(&f, reply).unwrap();
        let packet = replace_payload(&udp_packet(53, &nxdomain("db.example.cloud")), &dns).unwrap();
        assert_eq!(parse_packet(&packet).unwrap().addrs, vec![IpAddr::V4(ip)]);
        let dns_at = packet::IPV4_MIN + packet::UDP_HEADER;
        assert_eq!(
            &packet[dns_at..dns_at + 2],
            &ID.to_be_bytes(),
            "keeps the public question's ID"
        );
        assert_eq!(
            usize::from(u16::from_be_bytes([packet[2], packet[3]])),
            packet.len()
        );
        assert_eq!(
            crate::packet::checksum(&packet[..packet::IPV4_MIN]),
            0,
            "valid IPv4 header checksum"
        );
    }

    #[test]
    fn windows_completes_a_short_name_with_the_systems_own_suffix() {
        // The tunnel adapter's suffix, and (Windows) the network's own.
        let f = short_question(&query(ID, "git.crake.internal", RecordType::A)).unwrap();
        assert_eq!(f.name, "git");
        set_system_suffixes(vec!["Office.LAN.example.".into(), String::new()]);
        let f = short_question(&query(ID, "git.office.lan.example", RecordType::AAAA)).unwrap();
        assert_eq!((f.name.as_str(), f.qtype), ("git", RecordType::AAAA));
        // The question as it was asked, for the answer's CNAME.
        assert_eq!(f.query.name.to_ascii(), "git.office.lan.example.");
        // Two labels before it: a name of its own, not a short one.
        assert!(short_question(&query(ID, "a.git.office.lan.example", RecordType::A)).is_none());
        assert!(short_question(&query(ID, "wpad.office.lan.example", RecordType::A)).is_none());
        set_system_suffixes(Vec::new());
        assert!(short_question(&query(ID, "git.office.lan.example", RecordType::A)).is_none());
    }

    #[test]
    fn short_names_are_answered_with_a_tunnels_full_name() {
        // One label; not a full name, not one a network answers itself.
        let f = short_question(&query(ID, "expert.", RecordType::A)).unwrap();
        assert_eq!((f.id, f.name.as_str()), (ID, "expert"));
        assert!(short_question(&query(ID, "git.acme.internal", RecordType::A)).is_none());
        assert!(short_question(&query(ID, "wpad", RecordType::A)).is_none());
        assert!(short_question(&query(ID, "expert", RecordType::MX)).is_none());
        assert!(!short_name("-x") && !short_name("") && !short_name("a_b"));

        // "No such name", and "no such record" (a top-level domain).
        assert!(no_address(&nxdomain("expert")));
        assert!(no_address(&response("expert", &[])));
        let ip: Ipv4Addr = "10.40.8.37".parse().unwrap();
        assert!(!no_address(&response("expert", &[ip])));

        // It is the full name, then the tunnel's records for that.
        let tunnel = Message::from_vec(&response("expert.corp.acme.internal", &[ip])).unwrap();
        let answer = short_answer(&f, "expert.corp.acme.internal", tunnel).unwrap();
        let m = Message::from_vec(&answer).unwrap();
        assert_eq!(m.metadata.id, ID);
        assert_eq!(normalize(&m.queries[0].name.to_ascii()), "expert");
        match &m.answers[0].data {
            RData::CNAME(c) => assert_eq!(c.0.to_ascii(), "expert.corp.acme.internal."),
            other => panic!("not a CNAME: {other:?}"),
        }
        assert_eq!(normalize(&m.answers[0].name.to_ascii()), "expert");
        assert_eq!(records(&m), vec![IpAddr::V4(ip)]);
    }

    #[test]
    fn builds_queries() {
        let q = query(0xbeef, "db.example.cloud", RecordType::A);
        let m = Message::from_vec(&q).unwrap();
        assert_eq!(m.metadata.id, 0xbeef);
        assert_eq!(m.queries[0].query_type, RecordType::A);
        assert_eq!(normalize(&m.queries[0].name.to_ascii()), "db.example.cloud");
    }

    #[test]
    fn domains() {
        let d = vec!["acme.internal".to_owned(), "corp.internal.".to_owned()];
        assert!(in_domains("git.acme.internal", &d));
        assert!(in_domains("acme.internal", &d));
        assert!(in_domains("git.corp.internal", &d));
        assert!(!in_domains("notacme.internal", &d));
        assert!(!in_domains("example.com", &d));
        assert!(valid_domain("corp.example"));
        assert!(!valid_domain("bad domain"));
        assert!(!valid_domain("a..b"));
    }
}
