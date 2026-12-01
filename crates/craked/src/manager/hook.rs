//! The hook's calls: openconnect's script (and openvpn's and charon's)
//! reporting a tunnel up, reconnecting or down.

use super::*;

impl Manager {
    /// The tunnel lost its gateway and its engine is trying again: the
    /// panel's "Lost the gateway · trying again…".
    pub(super) fn lost_gateway(&self, name: &str, display: &str) {
        self.set_state(name, TunnelState::Connecting, false);
        if let Some(e) = self.tunnels.lock().unwrap().get_mut(name) {
            e.ups += 1;
            e.lost_at.get_or_insert_with(hosts::now);
        }
        self.record_gateway(
            name,
            super::record::GatewayEvent {
                message: format!("{display} lost the gateway. Trying again."),
                reason_text: self.while_lost(name),
                outage: Some(crake_proto::line::Outage::Lost),
            },
        );
    }

    /// openvpn says it's starting again (`>STATE:…,RECONNECTING,…`): a
    /// tunnel that was up lost its gateway. Its `--down` doesn't say so
    /// without persist-tun (`script_context` is "init" then, as when it
    /// stops), and until 2026-11-04 the tunnel stayed "Connected" with its
    /// device gone. Said once: openvpn may restart many times before it's
    /// back.
    pub(in crate::manager) fn openvpn_restarting(&self, name: &str) {
        let display = {
            let map = self.tunnels.lock().unwrap();
            match map.get(name) {
                Some(e) if e.state == TunnelState::Connected => e.config.display().to_owned(),
                _ => return,
            }
        };
        self.lost_gateway(name, &display);
    }

    /// More of a connected tunnel's networks as hints; whether any was new.
    fn add_hints(&self, name: &str, nets: &[String]) -> bool {
        let mut map = self.tunnels.lock().unwrap();
        let Some(info) = map.get_mut(name).and_then(|e| e.info.as_mut()) else {
            return false;
        };
        let mut added = false;
        for net in nets {
            if !info.split_include.contains(net) {
                info.split_include.push(net.clone());
                added = true;
            }
        }
        added
    }

    /// Apply one call from the hook. An error makes the hook fail, which makes
    /// openconnect give up on that step.
    pub async fn handle_hook(&self, msg: HookMessage) -> Result<()> {
        let (display, state, protocol, replacing, lost) = {
            let map = self.tunnels.lock().unwrap();
            let e = map
                .get(&msg.tunnel)
                .ok_or_else(|| anyhow!("unknown tunnel {}", msg.tunnel))?;
            (
                e.config.display().to_owned(),
                e.state,
                e.config.protocol,
                e.replacing,
                e.lost_at.is_some(),
            )
        };
        // Only a tunnel Crake started may report in.
        if state == TunnelState::Off || state == TunnelState::Trouble {
            bail!("{display} is not running");
        }
        let name = msg.tunnel.as_str();

        match msg.reason.as_str() {
            "pre-init" => Ok(()),
            "connect" | "reconnect" if replacing => {
                tracing::debug!(
                    tunnel = name,
                    "a connect from the openconnect being replaced"
                );
                Ok(())
            }
            "connect" | "reconnect" => {
                let info = match protocol {
                    crate::config::Protocol::Openvpn => {
                        // Windows' openvpn keeps the pushed DNS to itself:
                        // what its output said fills in what the hook lacks.
                        let mut env = msg.env.clone();
                        if let Some(p) = self.pushed.lock().unwrap().get(name) {
                            p.fill(&mut env);
                        }
                        crate::openvpn::env::info(&env)?
                    }
                    crate::config::Protocol::Ipsec => {
                        // charon calls updown once per pair of traffic
                        // selectors, and again when it signs in anew: one
                        // tunnel coming up once, each call's network a
                        // hint (a gateway with two networks showed only
                        // the first, 2026-10-20).
                        if state == TunnelState::Connected {
                            let more = crate::ipsec::env::info(&msg.env, &interface_name(name))?;
                            if self.add_hints(name, &more.split_include) {
                                self.sync_syn_race().await;
                                let _ = self.changes.send(name.to_owned());
                            }
                            return Ok(());
                        }
                        crate::ipsec::env::info(&msg.env, &interface_name(name))?
                    }
                    _ => TunnelInfo::from_env(&msg.env)?,
                };
                // What the engine handed over: its variables' names (values
                // may be personal), and what Crake made of them.
                tracing::debug!(
                    tunnel = name,
                    keys = ?msg.env.keys().collect::<Vec<_>>(),
                    ?info,
                    "the hook's {}",
                    msg.reason
                );
                if !crate::sys::tunnel_device(name, &info.device) {
                    bail!("device {} does not belong to {display}", info.device);
                }
                if let Some(addr) = info.address {
                    self.net
                        .assign(
                            &info.device,
                            addr,
                            info.prefix.unwrap_or(crate::hosts::V4_BITS),
                            info.mtu,
                        )
                        .await?;
                }
                if let Some((addr, prefix)) = info.address6 {
                    self.net.assign6(&info.device, addr, prefix).await?;
                }
                // openvpn without persist-tun closes its device at a
                // restart and opens a new one: its "up" is a first one, but
                // the tunnel is back, not new (until 2026-11-04 each of a
                // night's restarts logged "is up" again).
                let back = protocol == crate::config::Protocol::Openvpn && lost;
                self.tunnel_up(name, &display, info, msg.reason == "connect" && !back)
                    .await
            }
            "attempt-reconnect" => {
                self.lost_gateway(name, &display);
                Ok(())
            }
            "disconnect" => Ok(()), // the supervisor logs the end once the process exits
            other => {
                tracing::debug!(reason = other, "ignoring hook reason");
                Ok(())
            }
        }
    }
}
