//! A tunnel as craked lists it, read into the app's own type (moved out of
//! client.rs on 2026-12-04, when that file reached its size).

use std::collections::HashMap;

use crake_proto::TunnelState;
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error;
use zbus::OwnedVariant;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tunnel {
    pub name: String,
    pub display: String,
    /// off | connecting | connected | trouble
    pub state: String,
    pub hosts: u32,
    pub address: String,
    pub gateway: String,
    pub protocol: String,
    pub user: String,
    pub auth_args: Vec<String>,
    pub extra_args: Vec<String>,
    /// craked keeps a sign-in: switching on needs no new one.
    pub signed_in: bool,
    /// From IT (managed.d): read-only, with its policy in plain words.
    pub managed: bool,
    /// "ACME IT allows learning for **.acme.internal" (empty for your own).
    pub policy: String,
    pub full_tunnel: bool,
    pub managed_file: String,
    /// A managed tunnel's scope: names and networks it may learn.
    pub learn: Vec<String>,
    /// Domains whose names go to its DNS (pushed, plus configured).
    pub dns_domains: Vec<String>,
    /// "app" (added in Crake: may be changed), "config" or "managed".
    pub source: String,
    /// Networks the gateway pushed when it last connected (hints).
    pub split_include: Vec<String>,
    /// Who set a managed tunnel up ("ACME IT").
    pub organisation: String,
    /// An app tunnel's fields in text form (AddTunnel's keys), for editing.
    pub own: HashMap<String, String>,
    /// When it came up (seconds since the epoch; 0 when off).
    pub since: u64,
    /// How its packets travel now: DTLS, ESP, TLS, UDP, TCP (or unknown).
    pub transport: String,
    /// Its DNS servers, while up.
    pub dns: Vec<String>,
    /// Why it can't be switched on now: "Turn ACME off to use Nordbank.
    /// Both use 10.0.0.2 for DNS." (empty when it can).
    pub clash: String,
    /// Its DNS doesn't answer (craked answers known names from memory).
    pub dns_down: bool,
    /// In trouble: why, as the log says it (crake_proto::trouble).
    pub why: String,
    /// OpenVPN: the id of what its sign-in asks the user now (0: nothing);
    /// `Update::Asking` says what.
    pub asking: u32,
    /// A tunnel through a container: whether the container runs, as the
    /// app heard it from Docker (craked doesn't say it).
    pub machine: crate::model::machine::Running,
}

/// The certificate a tunnel signs in with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Certificate {
    /// Crake's copy, in the keyring.
    Kept,
    SmartCard,
    /// A file the configuration names.
    File,
}

impl Tunnel {
    /// What the service says of it; a word this Crake doesn't know is off.
    pub fn is(&self) -> TunnelState {
        let word = self.state.as_str();
        TunnelState::deserialize(IntoDeserializer::<Error>::into_deserializer(word))
            .unwrap_or(TunnelState::Off)
    }

    /// A container's: the command that signs its client in, as the person
    /// typed it (decided I); None when it has none.
    pub fn command(&self) -> Option<String> {
        // practices-allow types: the fields arrive as text over D-Bus
        let command = self.own.get("command")?;
        (!command.is_empty()).then(|| command.clone())
    }

    /// Its certificate, when it signs in with one.
    pub fn certificate(&self) -> Option<Certificate> {
        // practices-allow types: the fields arrive as text over D-Bus, and are read into a type here
        if self.own.get("sign_in")? != "certificate" {
            return None;
        }
        // practices-allow types: the fields arrive as text over D-Bus, and are read into a type here
        let certificate = &self.own["certificate"];
        Some(match certificate.split_once(':') {
            Some(("pkcs11", _)) => Certificate::SmartCard,
            // practices-allow types: craked's word for its own kept copy
            None if certificate == "keyring" => Certificate::Kept,
            Some(_) | None => Certificate::File,
        })
    }
}

/// A tunnel as craked's ListTunnels carries it, read into the app's type.
// practices-allow types: D-Bus carries the tunnel as a map; it's read into Tunnel here
pub(super) fn tunnel(d: &HashMap<String, OwnedVariant>) -> Tunnel {
    let text = |k: &str| {
        d.get(k)
            .and_then(|v| String::try_from(v.clone()).ok())
            .unwrap_or_default()
    };
    let strings = |k: &str| {
        d.get(k)
            .and_then(|v| Vec::<String>::try_from(v.clone()).ok())
            .unwrap_or_default()
    };
    let flag = |k: &str| {
        d.get(k)
            .and_then(|v| bool::try_from(v.clone()).ok())
            .unwrap_or(false)
    };
    Tunnel {
        name: text("name"),
        display: text("display_name"),
        state: text("state"),
        hosts: d
            .get("hosts")
            .and_then(|v| u32::try_from(v.clone()).ok())
            .unwrap_or(0),
        address: text("address"),
        gateway: text("gateway"),
        protocol: text("protocol"),
        user: text("user"),
        auth_args: strings("auth_args"),
        extra_args: strings("extra_args"),
        signed_in: flag("signed_in"),
        managed: flag("managed"),
        policy: text("policy"),
        full_tunnel: flag("full_tunnel"),
        managed_file: text("managed_file"),
        learn: strings("learn"),
        dns_domains: strings("dns_domains"),
        source: text("source"),
        split_include: strings("split_include"),
        organisation: text("organisation"),
        own: d
            .get("own")
            .and_then(|v| HashMap::<String, String>::try_from(v.clone()).ok())
            .unwrap_or_default(),
        since: d
            .get("since")
            .and_then(|v| u64::try_from(v.clone()).ok())
            .unwrap_or(0),
        transport: text("transport"),
        dns: strings("dns"),
        clash: text("clash"),
        dns_down: flag("dns_down"),
        why: text("why"),
        asking: d
            .get("asking")
            .and_then(|v| u32::try_from(v.clone()).ok())
            .unwrap_or(0),
        // The app's own: `model::machine::keep` carries it over.
        machine: crate::model::machine::Running::Unheard,
    }
}
