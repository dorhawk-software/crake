//! A tunnel that is another machine (`crate::link`). craked can't run
//! docker or ssh (its service and AppArmor profile keep it from the
//! person's home and Docker's socket), so the app starts the helper there
//! and hands craked the helper's stream; craked runs the engine on a device
//! of its own (docs/engineering/another-machine.md).

use tokio::io::{AsyncRead, AsyncWrite};

use super::*;
use crate::link::said::Said;

/// How long the helper has to say what it is.
#[cfg(any(target_os = "linux", target_os = "macos"))]
const HELLO_WAIT: Duration = Duration::from_secs(10);
/// The MTU of Crake's own device: no packet between the apps and the engine
/// is longer. The engine ends every connection here, so the VPN's own MTU
/// inside doesn't bound it.
#[cfg(any(target_os = "linux", target_os = "macos"))]
const MTU_BYTES: u16 = 1500;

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

    #[cfg(any(target_os = "linux", target_os = "macos"))]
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
        let hello = &started.hello;
        tracing::info!("{}: the other end is {}", config.display(), hello.helper.0);
        let wanted = interface_name(&config.name);
        let crate::link::tun::Tun { fd: tun, name } = crate::link::tun::open(&wanted)
            .with_context(|| format!("Crake couldn\u{2019}t make its device {wanted}"))?;
        // Linux: the name asked for; macOS: the utun the kernel named.
        let dev = &name;
        let own = own_addresses()?;
        self.net
            .assign(dev, own.v4, hosts::V4_BITS, Some(u32::from(MTU_BYTES)))
            .await?;
        self.net.assign6(dev, own.v6, hosts::V6_BITS).await?;
        let info = link_info(dev, own, hello);
        self.tunnel_up(&config.name, config.display(), info, true)
            .await?;
        let mut engine = tokio::spawn(crate::link::tun::carry(tun, started.session, MTU_BYTES));
        tokio::select! {
            _ = &mut engine => Ok((
                TunnelState::Trouble,
                Some("The link to the other machine ended.".into()),
            )),
            _ = &mut *stop_rx => {
                engine.abort();
                let _ = engine.await;
                Ok((TunnelState::Off, None))
            }
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    async fn run_link<T>(
        &self,
        _: &TunnelConfig,
        _: T,
        _: &mut oneshot::Receiver<Stop>,
    ) -> Result<Ended> {
        bail!("Tunnels through another machine aren\u{2019}t built for this system yet.")
    }
}

/// The addresses Crake gives its own device: the first no device has.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn own_addresses() -> Result<crate::link::address::Own> {
    let taken4: Vec<_> = crake_os::unix::interfaces()
        .into_iter()
        .map(|(_, a, _)| a)
        .collect();
    let taken6: Vec<_> = crake_os::unix::interfaces6()
        .into_iter()
        .map(|(_, a, _)| a)
        .collect();
    crate::link::address::Own::first_free(&taken4, &taken6)
        .context("Every address Crake gives its own devices is taken")
}

/// What the tunnel is: the helper's Hello, on Crake's own device.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn link_info(
    // practices-allow types: a network device's name, as the kernel takes it
    device: &str,
    own: crate::link::address::Own,
    hello: &crake_proto::link::Hello,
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
    TunnelInfo {
        device: device.to_owned(),
        gateway: hello.gateways.iter().find_map(v4),
        gateway6: hello.gateways.iter().find_map(v6),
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
