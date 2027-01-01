//! Learning from DNS: answers from a tunnel's DNS, names public DNS doesn't
//! know, and public names the company's DNS answers differently
//! (split-horizon).

use super::added::Follow;
use super::unasked::Asked;
use super::*;

/// Recent public answers kept to give log lines a name, before old ones go.
const SEEN_NAMES_MAX: usize = 4096;

/// What checking a split-horizon name's own addresses through a tunnel came to.
enum Checked {
    SaveFailed,
    /// They go through the tunnel now: the tunnel's answer is the one.
    Routed,
    /// They answer through it, but stay direct: you sent them direct, or
    /// the never list has them.
    LeftDirect,
    /// No answer through the tunnel: office-only, or a slow moment.
    Unreached,
    /// A public one of them answers directly too: nothing to split.
    NoSplit,
}

/// Why a split-horizon name's own address isn't the tunnel's to take:
/// Unreached when it doesn't answer through the tunnel (web ports),
/// NoSplit when its public one answers directly too. None: it answers
/// only through the tunnel.
// practices-allow types: the tunnel's firewall mark, as probe::through_tunnel takes it
async fn not_the_tunnels(mark: u32, private: IpAddr, public: Option<IpAddr>) -> Option<Checked> {
    let through = async {
        for port in WEB_PORTS {
            let addr = SocketAddr::new(private, port);
            if crate::probe::through_tunnel(addr, mark, WEB_PROBE)
                .await
                .is_some()
            {
                return true;
            }
        }
        false
    };
    let direct = async {
        let Some(public) = public else {
            return false;
        };
        let tries =
            WEB_PORTS.map(|port| crate::probe::direct(SocketAddr::new(public, port), DIRECT_WAIT));
        let [a, b] = tries;
        let (a, b) = tokio::join!(a, b);
        [a, b]
            .iter()
            .any(|t| matches!(t, crate::probe::DirectTry::Answered(_)))
    };
    let (through, direct) = tokio::join!(through, direct);
    if direct {
        return Some(Checked::NoSplit);
    }
    (!through).then_some(Checked::Unreached)
}

impl Manager {
    #[cfg(any(target_os = "macos", windows, test))]
    pub async fn tunnel_reply(
        &self,
        device: &str,
        // practices-allow types: original DNS wire question
        query: &[u8],
        // practices-allow types: unmodified DNS reply from the upstream resolver
        reply: Vec<u8>,
        // practices-allow types: wire bytes for the local DNS server
    ) -> Option<Vec<u8>> {
        if let (Some(tunnel), Some(parsed)) = (
            self.tunnel_of_device(device),
            crate::dns::parse_message(&reply),
        ) && !self.learn_from_dns(&tunnel, parsed).await
        {
            return crate::hush::reply_code(query, 2);
        }
        Some(reply)
    }

    /// Whether a list of what never goes through the tunnel on `device` has
    /// `name`: public DNS is asked then, though its domain is the tunnel's.
    #[cfg(any(target_os = "macos", windows, test))]
    // practices-allow types: a device's name, and a DNS question's
    pub fn goes_around(&self, device: &str, name: &str) -> bool {
        self.tunnel_of_device(device)
            .is_some_and(|tunnel| self.never_through(&tunnel).lists(name))
    }

    /// Called with each DNS answer from a tunnel's DNS servers, before the
    /// answer is let through. Names outside the tunnel's domains are ignored.
    /// False means an attempted route failed: withhold the whole reply.
    pub async fn learn_from_dns(&self, name: &str, answer: Answer) -> bool {
        if answer.addrs.is_empty() {
            return true;
        }
        if let Some(ok) = self.follow_from_dns(&answer).await {
            return ok;
        }
        if !dns::in_domains(&answer.name, &self.domains(name)) {
            return true;
        }
        // The last good answer, for when this DNS stops answering (7h).
        {
            let mut store = self.hosts.lock().unwrap();
            if store
                .tunnel(name)
                .remember(&answer.name, &answer.addrs, hosts::now())
            {
                store.save();
            }
        }
        self.learn_answer(name, &answer, Why::TunnelDomain).await
    }

    /// Called with each public DNS answer (a whole packet), before it's let
    /// through: `rescue_answer`'s packet carrying the tunnel's answer instead.
    pub async fn rescue(&self, packet: &[u8]) -> Option<Vec<u8>> {
        let payload = dns::public_payload(packet)?;
        let answer = self.rescue_answer(payload).await?;
        dns::replace_payload(packet, &answer)
    }

    /// Called with each public DNS answer (the DNS message), before it's let
    /// through. When it says a name doesn't exist, ask each tunnel that is
    /// up, in order. If one knows the name, route its addresses and return
    /// the tunnel's answer instead (as is a public name with a private
    /// address, `split_horizon`).
    pub async fn rescue_answer(&self, payload: &[u8]) -> Option<Vec<u8>> {
        match self.follow_answer(payload).await {
            Follow::NotAdded => {}
            Follow::Let => return None,
            Follow::Instead(answer) => return Some(answer),
        }
        if let Some(answer) = dns::parse_message(payload) {
            self.remember_names(&answer);
            if !self.asks_tunnels(&answer.name) {
                return None;
            }
            return self.split_horizon(payload).await;
        }
        let failure = dns::public_failure(payload)?;
        if !self.asks_tunnels(&failure.name) {
            return None;
        }
        if self.unknown.lock().unwrap().has(&failure, Instant::now()) {
            tracing::debug!(
                "rescue {}: no tunnel knew it lately; not asked again",
                failure.name
            );
            return None;
        }
        let mut asked = Asked::AllAnswered;
        for (tunnel, device, servers) in self.routed_tunnels() {
            if dns::in_domains(&failure.name, &self.domains(&tunnel)) {
                continue; // already this tunnel's name, and it said no
            }
            let learning = self.learning(&tunnel);
            if learning == crate::policy::Learning::FullTunnel {
                continue; // its DNS answers everything already
            }
            if learning.leaves_out(&failure.name) {
                continue;
            }
            let started = Instant::now();
            let reply = ask_within(&device, &servers, &failure.name, failure.qtype, RESCUE_WAIT);
            let Some(reply) = reply.await else {
                // Without the name: this log goes into reports.
                tracing::info!(
                    "a name public DNS doesn't know: {tunnel}'s DNS {servers:?} on {device} didn't answer in {:?}",
                    started.elapsed()
                );
                asked = Asked::OneDidnt;
                continue;
            };
            tracing::debug!(
                "rescue {} {}: {tunnel}'s DNS said {} with {} answers in {:?}",
                failure.name,
                failure.qtype,
                reply.metadata.response_code,
                reply.answers.len(),
                started.elapsed()
            );
            if reply.metadata.response_code != ResponseCode::NoError {
                // The tunnel's DNS knows the name, just not this record
                // (it refused or failed an AAAA for a name it has an A for,
                // as some company DNS servers do): "no such record", never
                // the public "no such name", which made Windows drop the
                // name's A answer too (CI's Windows, 2026-10-20).
                // Not for "no such name": the name isn't there either, and
                // unknown names are the common case.
                if reply.metadata.response_code != ResponseCode::NXDomain
                    && let Some(other) = other_family(failure.qtype)
                    && ask(&device, &servers, &failure.name, other)
                        .await
                        .is_some_and(|r| !dns::records(&r).is_empty())
                {
                    let mut empty = reply;
                    empty.metadata.response_code = ResponseCode::NoError;
                    empty.answers.clear();
                    return dns::rewrite(&failure, empty);
                }
                continue;
            }
            let addrs = dns::records(&reply);
            // A managed tunnel answers only for what its policy allows.
            if !addrs.is_empty()
                && !addrs
                    .iter()
                    .any(|a| learning.allows(Some(&failure.name), *a))
            {
                continue;
            }
            return self.rescued(&tunnel, &failure, reply).await;
        }
        tracing::debug!("rescue {}: no tunnel knows it ({asked:?})", failure.name);
        let mut unknown = self.unknown.lock().unwrap();
        unknown.keep(&failure, asked, Instant::now());
        None
    }

    /// Settings: "Find unknown names through your tunnels", but for one
    /// that never goes through them: its tunnel's address would lead
    /// nowhere.
    pub(super) fn asks_tunnels(&self, name: &str) -> bool {
        let settings = self.settings.lock().unwrap();
        settings.ask_unknown && !settings.never().lists(name)
    }

    /// Routes what a tunnel's DNS said about a name public DNS doesn't know,
    /// then hands its answer over: a failure instead when the route isn't saved.
    pub(super) async fn rescued(
        &self,
        // practices-allow types: a tunnel's name, the key every Manager call takes
        tunnel: &str,
        failure: &dns::Failure,
        reply: hickory_proto::op::Message,
        // practices-allow types: wire bytes for the local DNS server
    ) -> Option<Vec<u8>> {
        let answer = Answer {
            name: failure.name.clone(),
            addrs: dns::records(&reply),
        };
        if !self.learn_answer(tunnel, &answer, Why::PublicFailed).await {
            return failure.servfail();
        }
        dns::rewrite(failure, reply)
    }

    /// A public answer for a name under a tunnel's organisation (the
    /// gateway's own domain, e.g. acme.example): ask that tunnel's DNS too.
    /// When it knows an address the public DNS doesn't, private or one that
    /// answers only through the tunnel, that is the one that works (the
    /// public one often only lets the company in, or asks outsiders to sign
    /// in): route it and hand the app the tunnel's answer instead. A public
    /// answer that stands is kept by the system no longer than craked waits
    /// to ask again (`dns::capped`).
    pub(super) async fn split_horizon(&self, payload: &[u8]) -> Option<Vec<u8>> {
        let (question, public) = dns::public_answer(payload)?;
        let tunnels: Vec<_> = self
            .routed_tunnels()
            .into_iter()
            .filter(|(t, _, _)| {
                self.organisation(t)
                    .is_some_and(|org| dns::in_domains(&question.name, &[org]))
            })
            .collect();
        if tunnels.is_empty() {
            return None;
        }
        let left = self
            .no_split
            .lock()
            .unwrap()
            .left(&question, Instant::now());
        if let Some(left) = left {
            return dns::capped(payload, left);
        }
        let mut asked = Asked::AllAnswered;
        for (tunnel, device, servers) in tunnels {
            let learning = self.learning(&tunnel);
            if learning == crate::policy::Learning::FullTunnel
                || learning.leaves_out(&question.name)
            {
                continue;
            }
            let Some(reply) = ask(&device, &servers, &question.name, question.qtype).await else {
                asked = Asked::OneDidnt;
                continue;
            };
            if reply.metadata.response_code == ResponseCode::NXDomain {
                continue;
            }
            // A refused or failed question counts as no record of this
            // family (some company DNS servers refuse an AAAA for a name
            // they have an A for, as the rescue above allows for).
            let private = if reply.metadata.response_code == ResponseCode::NoError {
                own_of(&reply, &public, &learning, &question.name)
            } else {
                Vec::new()
            };
            if private.is_empty() {
                // Nothing private of this family, but maybe of the other:
                // then this family's public addresses would take the app
                // around the tunnel (an IPv6-first app went to the public
                // IPv6 address of a name whose private IPv4 address was
                // routed; CI's Mac, 2026-10-21). "No such record" instead.
                let Some(other) = other_family(question.qtype) else {
                    continue;
                };
                let Some(theirs) = ask(&device, &servers, &question.name, other).await else {
                    asked = Asked::OneDidnt;
                    continue;
                };
                let private = own_of(&theirs, &public, &learning, &question.name);
                if private.is_empty() {
                    continue;
                }
                let own = Answer {
                    name: question.name.clone(),
                    addrs: private,
                };
                match self.route_own(&tunnel, &own).await {
                    Checked::SaveFailed => return question.servfail(),
                    Checked::Routed => {}
                    Checked::Unreached => {
                        asked = asked.and(Asked::Unreached);
                        continue;
                    }
                    Checked::LeftDirect | Checked::NoSplit => continue,
                }
                let mut empty = reply;
                empty.metadata.response_code = ResponseCode::NoError;
                empty.answers.clear();
                return dns::rewrite(&question, empty);
            }
            let own = Answer {
                name: question.name.clone(),
                addrs: private,
            };
            match self.route_own(&tunnel, &own).await {
                Checked::SaveFailed => return question.servfail(),
                Checked::Unreached => asked = asked.and(Asked::Unreached),
                Checked::NoSplit => {}
                Checked::LeftDirect => return None,
                Checked::Routed => return dns::rewrite(&question, reply),
            }
        }
        let wait = self
            .no_split
            .lock()
            .unwrap()
            .keep(&question, asked, Instant::now());
        dns::capped(payload, wait)
    }

    /// Routes a split-horizon name's own addresses through `tunnel`, if they
    /// answer there (web ports). Unreached when they don't (some internal
    /// answers are for the office network only, and the public address
    /// would have been the better bet); NoSplit when a public one of them
    /// answers directly too (a name that only resolves differently there,
    /// as a CDN's does, needs no tunnel).
    // practices-allow types: a tunnel's name, the key every Manager call takes
    async fn route_own(&self, tunnel: &str, own: &Answer) -> Checked {
        let private = &own.addrs;
        let covered = |hosts: &Mutex<HostStore>| {
            let store = hosts.lock().unwrap();
            store
                .tunnels
                .get(tunnel)
                .is_some_and(|t| private.iter().all(|a| t.covers(*a)))
        };
        // Its other family's question routed them a moment ago.
        if covered(&self.hosts) {
            return Checked::Routed;
        }
        let Ok(entry) = self.entry(tunnel) else {
            return Checked::NoSplit;
        };
        let public = private.iter().copied().find(|a| !dns::is_private(*a));
        let mark = crate::routing::ids(entry.index).mark;
        if let Some(not) = not_the_tunnels(mark, private[0], public).await {
            return not;
        }
        let why = if public.is_some() {
            Why::OtherAddress
        } else {
            Why::PrivateAddress
        };
        if !self.learn_answer(tunnel, own, why).await {
            return Checked::SaveFailed;
        }
        if covered(&self.hosts) {
            Checked::Routed
        } else {
            Checked::LeftDirect
        }
    }

    /// The tunnel's organisation domain, from its gateway.
    pub(super) fn organisation(&self, tunnel: &str) -> Option<String> {
        let map = self.tunnels.lock().unwrap();
        dns::organisation(&map.get(tunnel)?.config.gateway)
    }

    pub(super) fn remember_names(&self, answer: &Answer) {
        if answer.addrs.is_empty() {
            return;
        }
        let mut seen = self.seen_names.lock().unwrap();
        if seen.len() > SEEN_NAMES_MAX {
            seen.retain(|_, (_, at)| at.elapsed() < SEEN_NAME_FOR);
        }
        let now = Instant::now();
        for a in &answer.addrs {
            let kept = keep_name(seen.get(a), &answer.name, now);
            seen.insert(*a, kept);
        }
    }

    pub(super) fn name_for(&self, addr: IpAddr) -> Option<String> {
        let seen = self
            .seen_names
            .lock()
            .unwrap()
            .get(&addr)
            .filter(|(_, at)| at.elapsed() < SEEN_NAME_FOR)
            .map(|(n, _)| n.clone());
        // Failing that, the name a tunnel's DNS gave this address last (an
        // app that kept the address in its own DNS cache, as browsers do,
        // reaches it without asking: probing finds it by address).
        seen.or_else(|| {
            let store = self.hosts.lock().unwrap();
            store
                .tunnels
                .values()
                .flat_map(|t| &t.answers)
                .filter(|(_, (addrs, _))| addrs.contains(&addr))
                .max_by_key(|(_, (_, at))| *at)
                .map(|(name, _)| name.clone())
        })
    }

    /// Route the addresses of one answer through the tunnel, and say so.
    pub(super) async fn learn_answer(&self, name: &str, answer: &Answer, why: Why) -> bool {
        let _ops = self.ops.lock().await;
        let Ok(Guarded {
            label,
            gateways: gw,
        }) = self.prepare(name)
        else {
            return false;
        };
        let learning = self.learning(name);
        let asks = self.asks(name);
        let mut sent = Vec::new();
        let mut confirmed = true;
        for addr in &answer.addrs {
            // Outside a managed tunnel's scope: not this tunnel's business.
            if !learning.allows(Some(&answer.name), *addr) {
                continue;
            }
            {
                let mut store = self.hosts.lock().unwrap();
                let th = store.tunnel(name);
                // Already sent, or sent direct by you.
                if th.covers(*addr) || th.direct.contains(addr) {
                    continue;
                }
            }
            // Already another tunnel's: two companies using the same
            // private address. One address goes through one tunnel; it
            // stays where it is, and the user may move it.
            if let Some(owner) = self.owner_of(*addr, name) {
                self.contested(name, &label, &owner, &answer.name, *addr);
                continue;
            }
            if self.never(Some(&answer.name), *addr) {
                continue;
            }
            if let Err(e) = guard(&label, Target::host(*addr), &gw) {
                self.record(
                    LogKind::LeftAlone,
                    name,
                    &format!("Left {} alone.", answer.name),
                    format!("{e:#}"),
                );
                continue;
            }
            // "Ask me first": found, not routed; the user decides.
            if asks {
                sent.push(addr.to_string());
                continue;
            }
            let how = match &why {
                Why::TunnelDomain => crate::hosts::How::Dns,
                Why::PublicFailed => crate::hosts::How::Inside,
                Why::PrivateAddress | Why::OtherAddress => crate::hosts::How::Split,
            };
            match self.learn_one(name, *addr, Some(&answer.name), how).await {
                Ok(()) => sent.push(addr.to_string()),
                Err(e) => {
                    confirmed = false;
                    self.log.system(
                        Some(name),
                        format!("Crake couldn’t confirm the route for {addr}."),
                        Some(e.to_string()),
                    );
                }
            }
        }
        if asks {
            let addrs: Vec<IpAddr> = sent.iter().filter_map(|a| a.parse().ok()).collect();
            let why = match why {
                Why::TunnelDomain => format!("Only {label}'s DNS knows it."),
                Why::PublicFailed => format!("Public DNS didn't know it; {label}'s DNS did."),
                Why::PrivateAddress => {
                    format!("Public name, private address: {label}'s DNS knows it.")
                }
                Why::OtherAddress => {
                    format!(
                        "{label}'s DNS knows another address, one that answers only through {label}."
                    )
                }
            };
            self.ask_first(name, &label, &answer.name, why, &addrs);
            return true;
        }
        if !sent.is_empty() {
            self.record_hosts(
                LogKind::Routed,
                name,
                &format!("Sent {} through {label}.", answer.name),
                                match why {
                    Why::TunnelDomain => format!(
                        "Only {label}'s DNS knows it, as {}. Routed before the first packet.",
                        sent.join(", ")
                    ),
                    Why::PublicFailed => format!(
                        "Public DNS didn't know it; {label}'s DNS knows it as {}. Routed before the first packet.",
                        sent.join(", ")
                    ),
                    Why::PrivateAddress => format!(
                        "Public name, private address: {label}'s DNS knows it as {}. Routed before the first packet.",
                        sent.join(", ")
                    ),
                    Why::OtherAddress => format!(
                        "{label}'s DNS knows it as {}, which answers only through {label}. Routed before the first packet.",
                        sent.join(", ")
                    ),
                },
                sent.clone(),
            );
        }
        confirmed
    }
}

/// Ask a tunnel's DNS servers, in order, about `name` (e.g. the question
/// that failed publicly). The socket is bound to the tunnel, so the
/// question can't leak elsewhere.
pub(super) async fn ask(
    device: &str,
    servers: &[Ipv4Addr],
    name: &str,
    qtype: RecordType,
) -> Option<Message> {
    ask_within(device, servers, name, qtype, TUNNEL_DNS_WAIT).await
}

/// `ask`, giving each server `wait` to answer.
pub(super) async fn ask_within(
    // practices-allow types: system interface name for socket binding
    device: &str,
    servers: &[Ipv4Addr],
    name: &str,
    qtype: RecordType,
    wait: Duration,
) -> Option<Message> {
    use std::hash::BuildHasher;
    for server in servers {
        let id = std::collections::hash_map::RandomState::new().hash_one(Instant::now()) as u16;
        let sock = tokio::net::UdpSocket::bind("0.0.0.0:0").await.ok()?;
        if let Err(e) = crate::sys::bind_device(&sock, device) {
            tracing::debug!("asking {server} about {name}: can't bind to {device}: {e}");
            return None;
        }
        if let Err(e) = sock.connect((*server, dns::PORT)).await {
            tracing::debug!("asking {server} about {name}: {e}");
            continue;
        }
        let query = dns::query(id, name, qtype);
        // practices-allow types: a DNS message, as it goes on the wire
        let answer = |reply: &[u8]| dns::parse_reply(reply, id, name);
        if let Some(reply) = exchange(&sock, &query, answer, wait).await {
            return Some(reply);
        }
    }
    None
}

/// How soon a question a tunnel's DNS hasn't answered is sent again,
/// within its wait: a lost datagram is the common silence. CI's Windows
/// (2026-12-07): ACME's DNS answered the AAAA in 41 ms and never the A
/// asked beside it, and the name stayed unknown.
const ASK_AGAIN: Duration = Duration::from_millis(250);

/// One question on a connected socket, sent again every ASK_AGAIN; the
/// first datagram `answer` reads as its answer, within `wait` in all.
pub(super) async fn exchange(
    sock: &tokio::net::UdpSocket,
    // practices-allow types: a DNS message, as it goes on the wire
    query: &[u8],
    // practices-allow types: a DNS message, as it goes on the wire
    answer: impl Fn(&[u8]) -> Option<Message>,
    wait: Duration,
) -> Option<Message> {
    let mut buf = vec![0u8; dns::BUFFER];
    let answered = async {
        let mut again = tokio::time::interval(ASK_AGAIN);
        loop {
            tokio::select! {
                _ = again.tick() => {
                    sock.send(query).await.ok()?;
                }
                got = sock.recv(&mut buf) => {
                    let n = got.ok()?;
                    if let Some(m) = answer(&buf[..n]) {
                        return Some(m);
                    }
                }
            }
        }
    };
    tokio::time::timeout(wait, answered).await.ok().flatten()
}

/// The name an address goes by after `name` was answered with it: the one
/// it has while that's fresh (looked up within SEEN_NAME_FOR; looking it
/// up again keeps it fresh), another name only once it has gone stale.
/// Many names can share one address (a company's DNS gave every name under
/// gitlab.initech.example the same one): the latest answer won, so one
/// stray lookup (a proxy auto-detect's wpad.gitlab.initech.example) renamed
/// every connection to it in the Traffic window.
fn keep_name(kept: Option<&(String, Instant)>, name: &str, now: Instant) -> (String, Instant) {
    match kept {
        Some((n, at)) if n != name && now.saturating_duration_since(*at) < SEEN_NAME_FOR => {
            (n.clone(), *at)
        }
        _ => (name.to_owned(), now),
    }
}

/// A tunnel's own addresses in its answer for a split-horizon name: not
/// among the public ones, and allowed by the tunnel's policy. Private
/// ones, or public ones (`route_own` then checks they need the tunnel).
fn own_of(
    reply: &Message,
    public: &[IpAddr],
    learning: &crate::policy::Learning,
    name: &str,
) -> Vec<IpAddr> {
    dns::records(reply)
        .into_iter()
        .filter(|a| !public.contains(a))
        .filter(|a| learning.allows(Some(name), *a))
        .collect()
}

/// An address question's other family (A for AAAA, AAAA for A).
fn other_family(qtype: RecordType) -> Option<RecordType> {
    match qtype {
        RecordType::A => Some(RecordType::AAAA),
        RecordType::AAAA => Some(RecordType::A),
        _ => None,
    }
}

#[cfg(test)]
mod name_tests {
    use super::*;

    /// A stand-in for a tunnel's DNS that loses the first question and
    /// answers the next, as one lost datagram does.
    async fn dns_losing_the_first() -> std::net::SocketAddr {
        let server = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let at = server.local_addr().unwrap();
        tokio::spawn(async move {
            let mut buf = vec![0u8; crate::dns::BUFFER];
            let _lost = server.recv_from(&mut buf).await.unwrap();
            let (_, from) = server.recv_from(&mut buf).await.unwrap();
            let mut reply =
                crate::dns::tests::response("git.acme.internal", &["10.40.1.10".parse().unwrap()]);
            reply[..2].copy_from_slice(&buf[..2]);
            server.send_to(&reply, from).await.unwrap();
        });
        at
    }

    /// A tunnel's DNS that takes over a second, as one on a bad Wi-Fi may.
    #[tokio::test]
    async fn a_slow_dns_still_finds_a_name_public_dns_doesnt_know() {
        const SLOW: Duration = Duration::from_millis(1200);
        let server = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let sock = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        sock.connect(server.local_addr().unwrap()).await.unwrap();
        tokio::spawn(async move {
            let mut buf = vec![0u8; crate::dns::BUFFER];
            let (n, from) = server.recv_from(&mut buf).await.unwrap();
            tokio::time::sleep(SLOW).await;
            server.send_to(&buf[..n], from).await.unwrap();
        });
        let name = "db.example.cloud";
        let query = crate::dns::query(7, name, RecordType::A);
        // practices-allow types: a DNS message, as it goes on the wire
        let answer = |reply: &[u8]| Message::from_vec(reply).ok();
        let reply = exchange(&sock, &query, answer, RESCUE_WAIT).await;
        assert!(reply.is_some(), "given up on within {RESCUE_WAIT:?}");
    }

    /// One lost datagram no longer loses the name: it's asked again
    /// within the wait.
    #[tokio::test]
    async fn a_lost_question_is_asked_again() {
        let sock = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        sock.connect(dns_losing_the_first().await).await.unwrap();
        let name = "git.acme.internal";
        let query = crate::dns::query(7, name, RecordType::A);
        // practices-allow types: a DNS message, as it goes on the wire
        let answer = |reply: &[u8]| crate::dns::parse_reply(reply, 7, name);
        let reply = exchange(&sock, &query, answer, TUNNEL_DNS_WAIT).await;
        let reply = reply.expect("answered the second time");
        assert_eq!(crate::dns::records(&reply).len(), 1);
    }

    /// A tunnel's own addresses for a split-horizon name: those public DNS
    /// didn't give, private or public (`route_own` checks a public one
    /// answers only through the tunnel), within the tunnel's policy.
    #[test]
    fn a_tunnels_own_addresses_are_those_public_dns_didnt_give() {
        let ip = |s: &str| -> IpAddr { s.parse().unwrap() };
        let v4 = |s: &str| -> Ipv4Addr { s.parse().unwrap() };
        let name = "intra.acme.example";
        let reply = Message::from_vec(&crate::dns::tests::response(
            name,
            &[v4("203.0.113.80"), v4("192.0.2.40"), v4("10.40.1.16")],
        ))
        .unwrap();
        let public = [ip("203.0.113.80")];
        let anything = crate::policy::Learning::Anything;
        assert_eq!(
            own_of(&reply, &public, &anything, name),
            [ip("192.0.2.40"), ip("10.40.1.16")]
        );
        // The same answer as public DNS's: nothing of its own.
        let same =
            Message::from_vec(&crate::dns::tests::response(name, &[v4("203.0.113.80")])).unwrap();
        assert!(own_of(&same, &public, &anything, name).is_empty());
    }

    #[test]
    fn an_address_keeps_its_name_while_it_is_fresh() {
        let t0 = Instant::now();
        let gitlab = keep_name(None, "gitlab.initech.example", t0);
        assert_eq!(gitlab.0, "gitlab.initech.example");
        // A stray lookup of another name with the same address: kept.
        let later = t0 + Duration::from_secs(60);
        let after = keep_name(Some(&gitlab), "wpad.gitlab.initech.example", later);
        assert_eq!(after, gitlab);
        // Looked up again: still that name, fresh again.
        let again = keep_name(Some(&after), "gitlab.initech.example", later);
        assert_eq!(again, ("gitlab.initech.example".to_owned(), later));
        // Gone stale: the next name takes it.
        let stale = later + SEEN_NAME_FOR;
        let other = keep_name(Some(&again), "git.initech.example", stale);
        assert_eq!(other, ("git.initech.example".to_owned(), stale));
    }
}
