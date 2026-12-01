//! What the manager writes to the log about a tunnel's decisions.

use super::*;

/// A host just sent through a tunnel, for the log.
pub(super) struct Sent {
    pub message: String,
    pub reason_text: String,
    pub dst: IpAddr,
    /// What the log draws when the row is opened.
    pub race: crake_proto::line::Race,
}

/// What a tunnel's gateway did, for the log.
pub(super) struct GatewayEvent {
    pub message: String,
    pub reason_text: String,
    /// Lost, or back after that: the log draws the stretch between.
    pub outage: Option<crake_proto::line::Outage>,
}

impl Manager {
    pub(super) fn record(&self, kind: LogKind, tunnel: &str, message: &str, reason: String) {
        self.record_hosts(kind, tunnel, message, reason, Vec::new());
    }

    /// A decision about specific addresses (so it can be undone).
    pub(super) fn record_hosts(
        &self,
        kind: LogKind,
        tunnel: &str,
        message: &str,
        reason: String,
        hosts: Vec<String>,
    ) {
        self.log.append(LogEntry {
            ts: crate::log::now(),
            kind,
            tunnel: Some(tunnel.to_owned()),
            message: message.to_owned(),
            reason: Some(reason),
            hosts,
            others: Vec::new(),
            short: None,
            race: None,
            outage: None,
        });
    }

    pub(super) fn record_gateway(&self, name: &str, event: GatewayEvent) {
        self.log.append(LogEntry {
            ts: crate::log::now(),
            kind: LogKind::System,
            tunnel: Some(name.to_owned()),
            message: event.message,
            reason: Some(event.reason_text),
            hosts: Vec::new(),
            others: Vec::new(),
            short: None,
            race: None,
            outage: event.outage,
        });
    }

    /// A host routed because `name` answered for it.
    pub(super) fn record_sent(&self, name: &str, sent: Sent) {
        self.log.append(LogEntry {
            ts: crate::log::now(),
            kind: LogKind::Routed,
            tunnel: Some(name.to_owned()),
            message: sent.message,
            reason: Some(sent.reason_text),
            hosts: vec![sent.dst.to_string()],
            others: Vec::new(),
            short: None,
            race: Some(sent.race),
            outage: None,
        });
    }

    /// A decision about a short name: asked, chosen or forgotten (the app
    /// offers the answer, or the way back, from `short`).
    pub(super) fn record_short(
        &self,
        kind: LogKind,
        tunnel: &str,
        message: &str,
        reason: String,
        short: crake_proto::ShortName,
    ) {
        self.log.append(LogEntry {
            ts: crate::log::now(),
            kind,
            tunnel: Some(tunnel.to_owned()),
            message: message.to_owned(),
            reason: Some(reason),
            hosts: Vec::new(),
            others: Vec::new(),
            race: None,
            outage: None,
            short: Some(short),
        });
    }
}
