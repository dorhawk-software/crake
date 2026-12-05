//! A tunnel looked up by name: its place, its name as shown and the
//! gateways a host it takes may not cover.

use super::*;
use crate::info::Gateways;

impl Manager {
    pub(super) fn entry(&self, name: &str) -> Result<Found> {
        let map = self.tunnels.lock().unwrap();
        let e = map
            .get(name)
            .ok_or_else(|| anyhow!("no tunnel named {name}"))?;
        let gws = e
            .info
            .as_ref()
            .map(TunnelInfo::gateways)
            .unwrap_or_default();
        Ok(Found {
            index: e.index,
            label: e.config.display().to_owned(),
            gateways: gws,
        })
    }

    /// Label and the gateways to protect (current, or the IPv4 one last
    /// seen).
    pub(super) fn prepare(&self, name: &str) -> Result<Guarded> {
        let Found {
            label, gateways, ..
        } = self.entry(name)?;
        let saved = self
            .hosts
            .lock()
            .unwrap()
            .tunnels
            .get(name)
            .and_then(|t| t.gateway);
        Ok(Guarded {
            label,
            gateways: gateways.or_saved(saved),
        })
    }
}

/// A tunnel's place, its name as shown, and its gateways now.
pub(super) struct Found {
    pub(super) index: usize,
    pub(super) label: String,
    pub(super) gateways: Gateways,
}

/// A tunnel's name as shown and the gateways a host may not cover (now,
/// or the IPv4 one last seen).
pub(super) struct Guarded {
    pub(super) label: String,
    pub(super) gateways: Gateways,
}
