//! A tunnel that is another machine (`crate::link`). craked can't run
//! docker or ssh (its service and AppArmor profile keep it from the
//! person's home and Docker's socket), so the app starts the helper there
//! and hands craked the helper's stream; craked runs the engine on a device
//! of its own (docs/engineering/another-machine.md). The tunnel connects
//! when the VPN in the machine is up: until then it waits for the person
//! to sign in there (the panel's "Waiting for you"); down again, what goes
//! through it stays routed and waits for it ("Its VPN is down").

use crake_proto::link::{Inside, Vpn};
use tokio::io::{AsyncRead, AsyncWrite};

use super::*;
use crate::link::said::Said;

/// How long the helper has to say what it is.
const HELLO_WAIT: Duration = Duration::from_secs(10);
/// The MTU of Crake's own device: no packet between the apps and the engine
/// is longer. The engine ends every connection here, so the VPN's own MTU
/// inside doesn't bound it.
const MTU_BYTES: u16 = 1500;
/// How long a stopped engine's connections get to go (`ended`).
const GONE_WAIT: Duration = Duration::from_secs(5);

/// Waits until the engine's connections are gone, so none is left for the
/// runtime's shutdown to drop (`link::Alive`).
async fn ended(gone: crate::link::Gone) {
    if tokio::time::timeout(GONE_WAIT, gone.all()).await.is_err() {
        tracing::warn!("link: a connection outlived its engine by {GONE_WAIT:?}");
    }
}

/// How a run ended, and why when it isn't Off.
type Ended = (TunnelState, Option<String>);

impl Manager {
    /// The helper of the tunnel `name` is reached over `io`: switch it on.
    /// `said` is what started it says on its way out, for a link that ends
    /// in trouble.
    pub fn link<T>(self: &Arc<Self>, name: &str, io: T, said: Said) -> Result<()>
    where
        T: AsyncRead + AsyncWrite + Send + Unpin + 'static,
    {
        let (config, stop_rx) = {
            let mut map = self.tunnels.lock().unwrap();
            let e = map
                .get_mut(name)
                .ok_or_else(|| anyhow!("no tunnel named {name}"))?;
            if e.config.protocol != crate::config::Protocol::Link {
                bail!(
                    "{} isn\u{2019}t a tunnel through another machine.",
                    e.config.display()
                );
            }
            if matches!(e.state, TunnelState::Connecting | TunnelState::Connected) {
                bail!("{} is already on", e.config.display());
            }
            if e.running {
                bail!("{} is still switching off", e.config.display());
            }
            let (tx, rx) = oneshot::channel();
            e.stop = Some(tx);
            e.running = true;
            e.state = TunnelState::Connecting;
            e.why = None;
            e.info = None;
            (e.config.clone(), rx)
        };
        let _ = self.changes.send(name.to_owned());
        let line = format!("Switched {} on.", config.display());
        self.log.system(Some(name), line, None);
        let this = Arc::clone(self);
        tokio::spawn(async move { this.supervise_link(config, io, said, stop_rx).await });
        Ok(())
    }

    async fn supervise_link<T>(
        self: Arc<Self>,
        config: TunnelConfig,
        io: T,
        said: Said,
        mut stop_rx: oneshot::Receiver<Stop>,
    ) where
        T: AsyncRead + AsyncWrite + Send + Unpin + 'static,
    {
        let name = config.name.clone();
        let label = config.display().to_owned();
        let (state, reason) = match self.run_link(&config, io, &mut stop_rx).await {
            Ok(end) => end,
            Err(e) => {
                tracing::error!("{label}: {e:#}");
                (TunnelState::Trouble, Some(format!("{e:#}")))
            }
        };
        // A reason comes only with trouble (`Ended`).
        let reason = match reason {
            Some(why) => Some(said.after(why).await),
            None => None,
        };
        self.finish(&name, &label, state, reason).await;
    }

    async fn run_link<T>(
        &self,
        config: &TunnelConfig,
        io: T,
        stop_rx: &mut oneshot::Receiver<Stop>,
    ) -> Result<Ended>
    where
        T: AsyncRead + AsyncWrite + Send + Unpin + 'static,
    {
        let started = tokio::select! {
            started = tokio::time::timeout(HELLO_WAIT, crake_link::Session::start(io)) => {
                started.map_err(|_| anyhow!(
                    "The other machine didn\u{2019}t say what it is within {} seconds.",
                    HELLO_WAIT.as_secs()
                ))??
            }
            _ = &mut *stop_rx => return Ok((TunnelState::Off, None)),
        };
        tracing::info!(
            "{}: the other end is {}",
            config.display(),
            started.hello.helper.0
        );
        let wanted = interface_name(&config.name);
        let own = own_addresses()?;
        let tun = self
            .device(&wanted, own.v4)
            .await
            .with_context(|| format!("Crake couldn\u{2019}t make its device {wanted}"))?;
        // Linux and Windows: the name asked for; macOS: the utun the kernel
        // named.
        let dev = tun.name.clone();
        let ended = self
            .carry_link(config, Opened { tun, own, started }, stop_rx)
            .await;
        #[cfg(windows)]
        crate::link::device::close(&self.cfg.openvpn, &dev).await;
        #[cfg(not(windows))]
        drop(dev);
        ended
    }

    /// Crake's own device for the tunnel, `wanted`, with its IPv4 address.
    #[cfg(not(windows))]
    async fn device(
        &self,
        // practices-allow types: a network device's name, as the system takes it
        wanted: &str,
        _: std::net::Ipv4Addr,
    ) -> Result<crate::link::device::Tun> {
        Ok(crate::link::device::open(wanted)?)
    }

    #[cfg(windows)]
    async fn device(
        &self,
        // practices-allow types: a network device's name, as the system takes it
        wanted: &str,
        address: std::net::Ipv4Addr,
    ) -> Result<crate::link::device::Tun> {
        crate::link::device::open(&self.cfg.openvpn, wanted, address).await
    }

    /// The device carried until the link ends or the tunnel is switched
    /// off; routed as the VPN in the machine comes and goes.
    async fn carry_link(
        &self,
        config: &TunnelConfig,
        opened: Opened,
        stop_rx: &mut oneshot::Receiver<Stop>,
    ) -> Result<Ended> {
        let Opened { tun, own, started } = opened;
        let crake_link::Started {
            session, mut vpn, ..
        } = started;
        let dev = tun.name.clone();
        self.net
            .assign(&dev, own.v4, hosts::V4_BITS, Some(u32::from(MTU_BYTES)))
            .await?;
        self.net.assign6(&dev, own.v6, hosts::V6_BITS).await?;
        let crate::link::Watch { alive, gone } = crate::link::Watch::default();
        let carried = crate::link::device::carry(tun.fd, session, MTU_BYTES, alive);
        let mut engine = tokio::spawn(carried);
        let mut seen = Seen::Never;
        // Once the helper stops saying, its link is ending too.
        let mut saying = true;
        loop {
            let now = vpn.borrow_and_update().clone();
            seen = self
                .vpn_now(config, Device { dev: &dev, own }, now, seen)
                .await?;
            tokio::select! {
                _ = &mut engine => {
                    ended(gone).await;
                    return Ok((
                        TunnelState::Trouble,
                        Some("The link to the other machine ended.".into()),
                    ));
                }
                _ = &mut *stop_rx => {
                    engine.abort();
                    let _ = engine.await;
                    ended(gone).await;
                    return Ok((TunnelState::Off, None));
                }
                said = vpn.changed(), if saying => saying = said.is_ok(),
            }
        }
    }

    /// The VPN's state, as the helper said it after `seen`: up for the
    /// first time, the tunnel connects; up again, it's back; down after
    /// being up, it waits with its hosts still routed.
    async fn vpn_now(
        &self,
        config: &TunnelConfig,
        device: Device<'_>,
        now: Vpn,
        seen: Seen,
    ) -> Result<Seen> {
        let (name, display) = (&config.name, config.display());
        match (now, seen) {
            (Vpn::Up(inside), seen @ (Seen::Never | Seen::Down)) => {
                if let Some(e) = self.tunnels.lock().unwrap().get_mut(name) {
                    e.machine_stopped = false;
                }
                let info = link_info(device.dev, device.own, &inside);
                self.tunnel_up(name, display, info, seen == Seen::Never)
                    .await?;
                Ok(Seen::Up(inside))
            }
            (Vpn::Up(inside), Seen::Up(was)) if inside != was => {
                let info = link_info(device.dev, device.own, &inside);
                self.vpn_changed(name, info).await?;
                Ok(Seen::Up(inside))
            }
            (Vpn::Down, Seen::Up(_)) => {
                self.vpn_down(config);
                Ok(Seen::Down)
            }
            // Nothing new: still waiting, still down, or up as it was.
            (_, seen) => Ok(seen),
        }
    }

    /// The VPN in the machine changed while up (its DNS, its domains, its
    /// gateways; a reconnect too quick to be seen as down): routed and
    /// asked as it is now. Nothing went down, so the log says nothing.
    /// Until 2026-12-05 it was followed only once it went down and up.
    async fn vpn_changed(&self, name: &str, info: TunnelInfo) -> Result<()> {
        self.routed_up(name, &info).await?;
        if let Some(e) = self.tunnels.lock().unwrap().get_mut(name) {
            e.info = Some(info.clone());
        }
        self.asked_up(name, &info).await;
        let _ = self.changes.send(name.to_owned());
        Ok(())
    }

    /// The VPN in the machine went down: the panel's "Its VPN is down".
    /// What goes through the tunnel stays routed, so it isn't sent direct
    /// meanwhile; it can't be reached until the VPN is back.
    fn vpn_down(&self, config: &TunnelConfig) {
        let (name, display) = (&config.name, config.display());
        let machine =
            crake_proto::link::machine(&config.gateway).map_or_else(|| display.to_owned(), |m| m.0);
        self.set_state(name, TunnelState::Connecting, false);
        let said = {
            let mut map = self.tunnels.lock().unwrap();
            let Some(e) = map.get_mut(name) else { return };
            e.ups += 1;
            e.lost_at.get_or_insert_with(hosts::now);
            e.machine_stopped
        };
        // Its machine stopped, and the log said so: that's why.
        if said {
            return;
        }
        self.record_gateway(
            name,
            super::record::GatewayEvent {
                message: format!("The VPN in {machine} is down."),
                reason_text: format!(
                    "What goes through {display} can\u{2019}t be reached until it\u{2019}s back. Everything else is as it was."
                ),
                outage: Some(crake_proto::line::Outage::Lost),
            },
        );
    }
}

impl Manager {
    /// The app heard the machine of a tunnel that's on stop (Docker's
    /// `die`; craked doesn't hear Docker): the log says so, as the
    /// prototype does ("acme-vpn stopped."), once, and its VPN going down
    /// with it isn't said again. Any other tunnel, or one that's off or
    /// already in trouble: nothing.
    pub fn machine_stopped(&self, name: &str) -> Result<()> {
        let config = {
            let mut map = self.tunnels.lock().unwrap();
            let e = map
                .get_mut(name)
                .ok_or_else(|| anyhow!("no tunnel named {name}"))?;
            // Connecting or connected; one in trouble stopped already.
            let on = matches!(e.state, TunnelState::Connecting | TunnelState::Connected);
            if e.config.protocol != crate::config::Protocol::Link || !on || e.machine_stopped {
                return Ok(());
            }
            e.machine_stopped = true;
            e.config.clone()
        };
        let display = config.display();
        let machine =
            crake_proto::link::machine(&config.gateway).map_or_else(|| display.to_owned(), |m| m.0);
        self.record_gateway(
            name,
            super::record::GatewayEvent {
                message: format!("{machine} stopped."),
                reason_text: format!(
                    "What goes through {display} can\u{2019}t be reached until it runs again. Everything else is as it was."
                ),
                outage: Some(crake_proto::line::Outage::Lost),
            },
        );
        Ok(())
    }

    /// A tunnel through another machine, up for the first time: what the
    /// log says (another-machine/prototype.html: "ACME connected. The VPN
    /// in acme-vpn is up. Names under acme.internal are asked there."),
    /// with the domains its DNS is asked for. None for any other tunnel.
    pub(super) fn link_up(
        &self,
        name: &str,
        // practices-allow types: the tunnel's domains, as its TunnelInfo keeps them
        asked_there: &[String],
    ) -> Option<super::record::GatewayEvent> {
        let (display, machine) = {
            let map = self.tunnels.lock().unwrap();
            let config = &map.get(name)?.config;
            if config.protocol != crate::config::Protocol::Link {
                return None;
            }
            let machine = crake_proto::link::machine(&config.gateway)?;
            (config.display().to_owned(), machine)
        };
        let mut why = format!("The VPN in {} is up.", machine.0);
        if !asked_there.is_empty() {
            why += &format!(" Names under {} are asked there.", asked_there.join(", "));
        }
        Some(super::record::GatewayEvent {
            message: format!("{display} connected."),
            reason_text: why,
            outage: None,
        })
    }
}

/// What the tunnel has seen of the VPN since it was switched on.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Seen {
    /// Not up yet: waiting for the person to sign in there.
    Never,
    /// Up, as the helper said it last.
    Up(Inside),
    /// Up before, down now.
    Down,
}

/// Crake's own device for the tunnel, and its addresses.
#[derive(Clone, Copy)]
struct Device<'a> {
    // practices-allow types: a network device's name, as the kernel takes it
    dev: &'a str,
    own: crate::link::address::Own,
}

/// A link past its Hello, on Crake's own device.
struct Opened {
    tun: crate::link::device::Tun,
    own: crate::link::address::Own,
    started: crake_link::Started,
}

/// The addresses Crake gives its own device: the first no device has.
fn own_addresses() -> Result<crate::link::address::Own> {
    let taken4: Vec<_> = crate::sys::interfaces()
        .into_iter()
        .map(|(_, a, _)| a)
        .collect();
    let taken6: Vec<_> = crate::sys::interfaces6()
        .into_iter()
        .map(|(_, a, _)| a)
        .collect();
    crate::link::address::Own::first_free(&taken4, &taken6)
        .context("Every address Crake gives its own devices is taken")
}

/// What the tunnel is: the VPN as the helper sees it, on Crake's own
/// device.
fn link_info(
    // practices-allow types: a network device's name, as the kernel takes it
    device: &str,
    own: crate::link::address::Own,
    hello: &Inside,
) -> TunnelInfo {
    use std::net::IpAddr;
    let v4 = |a: &IpAddr| match a {
        IpAddr::V4(a) => Some(*a),
        IpAddr::V6(_) => None,
    };
    let v6 = |a: &IpAddr| match a {
        IpAddr::V6(a) => Some(*a),
        IpAddr::V4(_) => None,
    };
    let gateway = hello.gateways.iter().find_map(v4);
    let gateway6 = hello.gateways.iter().find_map(v6);
    let first = [gateway.map(IpAddr::V4), gateway6.map(IpAddr::V6)];
    TunnelInfo {
        device: device.to_owned(),
        gateway,
        gateway6,
        more_gateways: hello
            .gateways
            .iter()
            .copied()
            .filter(|g| !first.contains(&Some(*g)))
            .collect(),
        address: Some(own.v4),
        prefix: Some(hosts::V4_BITS),
        mtu: Some(u32::from(MTU_BYTES)),
        dns: hello.dns.iter().filter_map(v4).collect(),
        address6: Some((own.v6, hosts::V6_BITS)),
        dns6: hello.dns.iter().filter_map(v6).collect(),
        servers: hello.dns.clone(),
        domains: hello.domains.iter().map(|d| d.0.clone()).collect(),
        split_include: Vec::new(),
        split_exclude: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use std::net::IpAddr;

    use super::*;
    use crate::manager::host_ops::guard;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    /// A client inside that speaks to several gateways (a second for
    /// failover, one over IPv6): every one of them stays direct.
    #[test]
    fn every_gateway_the_helper_reports_stays_direct() {
        let hello = Inside {
            addresses: vec![ip("10.40.255.7")],
            dns: vec![ip("10.40.0.53")],
            domains: Vec::new(),
            gateways: vec![
                ip("192.0.2.10"),
                ip("2001:db8::10"),
                ip("198.51.100.10"),
                ip("2001:db8::11"),
            ],
        };
        let own = crate::link::address::Own {
            v4: "100.96.0.2".parse().unwrap(),
            v6: "fd96::2".parse().unwrap(),
        };
        let gws = link_info("crake-acme", own, &hello).gateways();
        assert_eq!(
            gws.0, hello.gateways,
            "the helper's gateways, all and in order"
        );
        for network in ["198.51.100.0/24", "2001:db8::/64", "192.0.2.10"] {
            let err = guard("ACME", network.parse().unwrap(), &gws, true).unwrap_err();
            assert!(
                err.to_string().contains("would cut the tunnel off"),
                "{network} covers a gateway and was let through: {err}"
            );
        }
        guard("ACME", "203.0.113.0/24".parse().unwrap(), &gws, true)
            .expect("a network that covers no gateway is routed");
    }
}
