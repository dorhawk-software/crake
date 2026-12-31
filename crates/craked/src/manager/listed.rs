//! Names you listed ("Only what I list") or added to a tunnel, on Windows
//! and macOS: always asked of craked's own DNS server, as a tunnel's
//! domains are. Until 2026-12-31 only the server that stands in for the
//! system's DNS saw them, so whenever Crake gave the system its DNS back
//! (`stand_in`), they stopped resolving for two minutes (issue #31).
//! Linux watches the system's answers instead, and never steps aside.

use super::*;
use crate::added::{Name, What};
use crate::policy::Learning;
use crate::stand_in::LISTED;

impl Manager {
    /// The domains of what's listed for the tunnels that are up, less those
    /// another link of Crake's has: a tunnel's own, or one kept private.
    // practices-allow types: DNS domains, as `Resolved::set_link` takes them
    fn listed_domains(&self) -> Vec<String> {
        let up: Vec<TunnelConfig> = {
            let map = self.tunnels.lock().unwrap();
            let up = map.values().filter(|e| e.routed);
            up.map(|e| e.config.clone()).collect()
        };
        let mut taken = self.hush_last.lock().unwrap().clone().unwrap_or_default();
        taken.extend(up.iter().flat_map(|config| self.domains(&config.name)));
        let store = self.hosts.lock().unwrap();
        let mut found = std::collections::BTreeSet::<Name>::new();
        for config in &up {
            if let Learning::Only { names, .. } = config.learning() {
                found.extend(names.iter().map(|entry| entry.domain().clone()));
            }
            let added = store
                .tunnels
                .get(&config.name)
                .into_iter()
                .flat_map(|t| &t.added);
            found.extend(added.filter_map(|a| match &a.what {
                What::Name(name) => Some(name.clone()),
                What::Like(pattern) => Some(pattern.domain().clone()),
                What::Target(_) => None,
            }));
        }
        let all = found.iter().map(|name| name.as_str().to_owned());
        all.filter(|domain| !dns::in_domains(domain, &taken))
            .collect()
    }

    /// What's listed handed to the system anew, if it changed or another
    /// program took it away.
    pub(super) async fn update_listed(&self) {
        if cfg!(target_os = "linux") || !(self.cfg.apply_network && self.cfg.use_resolved) {
            return;
        }
        let mut last = self.listed_last.lock().await;
        // Stopping: what's here goes with craked (`shutdown`), nothing new.
        if self.stopping.load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let domains = self.listed_domains();
        if *last == domains && self.resolved.link_as_set(LISTED, &domains, false).await {
            return;
        }
        if domains.is_empty() {
            self.resolved.revert(LISTED).await;
        } else if let Err(e) = self.resolved.set_link(LISTED, &[], &domains, false).await {
            tracing::error!("asking Crake for the names you listed: {e:#}");
            return;
        }
        self.resolved.flush().await;
        *last = domains;
    }

    /// Whether you listed `name`, or added it, for a tunnel that's up.
    /// Settings' never list is `rescue_answer`'s to keep (`asks_tunnels`).
    #[cfg(any(target_os = "macos", windows, test))]
    fn lists(&self, name: &Name) -> bool {
        if self.following(name).is_some() {
            return true;
        }
        let map = self.tunnels.lock().unwrap();
        map.values()
            .filter(|e| e.routed)
            .any(|e| match e.config.learning() {
                Learning::Only { names, except, .. } => {
                    let listed = names.iter().any(|own| own.takes(name.as_str()));
                    listed && !except.lists(name.as_str())
                }
                Learning::Anything | Learning::FullTunnel => false,
            })
    }

    /// The tunnels' answer about a name you listed, for when the network's
    /// DNS has none: nothing else is asked of them then, or every public
    /// name would go to a company while a network's DNS is silent.
    #[cfg(any(target_os = "macos", windows, test))]
    pub async fn listed_answer(
        &self,
        name: &Name,
        // practices-allow types: a DNS message as it came
        query: &[u8],
        // practices-allow types: a DNS message as it goes out
    ) -> Option<Vec<u8>> {
        if !self.lists(name) {
            return None;
        }
        let unknown = crate::hush::reply_code(query, dns::NO_SUCH_NAME)?;
        self.rescue_answer(&unknown).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Protocol;

    fn manager(dir: &std::path::Path) -> Arc<Manager> {
        let tunnel = |name: &str| {
            let gateway = format!("vpn.{name}.example");
            TunnelConfig::new(name, &gateway, Protocol::Anyconnect)
        };
        let mut nordbank = tunnel("nordbank");
        nordbank.dns_domains = vec!["nordbank.internal".into()];
        Manager::new(Config {
            log_path: dir.join("log"),
            state_path: dir.join("hosts.json"),
            managed_dir: dir.join("managed.d"),
            probing: false,
            use_resolved: false,
            apply_network: false,
            tunnels: vec![nordbank, tunnel("initech")],
            ..Default::default()
        })
        .unwrap()
    }

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    /// Only while their tunnel is up, and never a domain a tunnel's own DNS
    /// answers for: that one is asked directly.
    #[tokio::test]
    async fn listed_names_come_to_crake_while_their_tunnel_is_up() {
        let dir = tempfile::tempdir().unwrap();
        let m = manager(dir.path());
        for what in [
            "git.initech.example",
            "**.build.initech.example",
            "10.40.0.0/16",
        ] {
            m.add("initech", &what.parse().unwrap()).await.unwrap();
        }
        let wiki = "wiki.nordbank.internal".parse().unwrap();
        m.add("nordbank", &wiki).await.unwrap();
        assert_eq!(m.listed_domains(), Vec::<String>::new());
        m.set_routed("initech", true);
        m.set_routed("nordbank", true);
        assert_eq!(
            m.listed_domains(),
            ["build.initech.example", "git.initech.example"]
        );
        m.set_routed("initech", false);
        assert_eq!(m.listed_domains(), Vec::<String>::new());
    }

    /// "Only what I list" is a list too; the never list wins over it.
    #[tokio::test]
    async fn only_what_i_list_is_listed() {
        let dir = tempfile::tempdir().unwrap();
        let m = manager(dir.path());
        let own: crate::own::OwnTunnel = serde_json::from_str(
            r#"{"name": "initech", "display_name": "Initech", "gateway": "vpn.initech.example",
                "protocol": "anyconnect", "mode": "list", "list": ["**.initech.example"],
                "except": ["nina.initech.example"]}"#,
        )
        .unwrap();
        for entry in m.tunnels.lock().unwrap().values_mut() {
            entry.config.own = Some(own.clone());
        }
        assert!(!m.lists(&name("git.initech.example")), "its tunnel is off");
        m.set_routed("initech", true);
        assert_eq!(m.listed_domains(), ["initech.example"]);
        assert!(m.lists(&name("git.initech.example")));
        assert!(!m.lists(&name("www.example.org")));
        assert!(!m.lists(&name("nina.initech.example")), "left out");
        m.set_setting("never", "wiki.initech.example")
            .await
            .unwrap();
        assert!(!m.asks_tunnels("wiki.initech.example"));
        assert!(m.asks_tunnels("git.initech.example"));
    }

    /// A public name is never asked of a company because the network's DNS
    /// was silent.
    #[tokio::test]
    async fn a_name_that_isnt_listed_gets_no_answer_from_a_tunnel() {
        let dir = tempfile::tempdir().unwrap();
        let m = manager(dir.path());
        m.set_routed("initech", true);
        let query = dns::query(7, "www.example.org", hickory_proto::rr::RecordType::A);
        assert_eq!(
            m.listed_answer(&name("www.example.org"), &query).await,
            None
        );
    }
}
