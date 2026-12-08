//! OpenVPN tunnels (CLAUDE.md, 7i): craked runs `openvpn` with the profile
//! it keeps (`run`), answers its management interface (`listen`,
//! `sign_in`), and asks the app what only the user can answer (here).

use super::*;

mod listen;
mod run;
mod sign_in;

impl Manager {
    /// What a tunnel's sign-in asks the user now (D-Bus `Asking`).
    pub fn asking(&self, tunnel: &str) -> Option<BTreeMap<String, String>> {
        let map = self.tunnels.lock().unwrap();
        Some(map.get(tunnel)?.asking.as_ref()?.0.to_map())
    }

    /// The user's answer to question `id` (D-Bus `Answer`).
    pub fn answer(&self, tunnel: &str, id: u32, text: String) -> Result<()> {
        let map = self.tunnels.lock().unwrap();
        let e = map
            .get(tunnel)
            .ok_or_else(|| anyhow!("no tunnel named {tunnel}"))?;
        match &e.asking {
            Some((ask, answers)) if ask.id == id => {
                let _ = answers.send((id, text));
                Ok(())
            }
            asking => {
                // Said, as two IPsec journeys once waited for an answer
                // that never came (2026-12-04, 2026-12-08).
                let asked = asking.as_ref().map(|(ask, _)| ask.id);
                tracing::info!(
                    tunnel,
                    got = id,
                    ?asked,
                    "an answer to a question not asked now, refused"
                );
                bail!("{} isn\u{2019}t asking that any more.", e.config.display())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Connected, the sign-in is over: what it asked goes, though openvpn's
    /// own CONNECTED (`Do::Done`) may come after the hook's "up". Until
    /// 2026-12-06 the browser's question stood for that moment, and CI's
    /// release run (47608417731) saw Initech connected and still asking.
    #[tokio::test]
    async fn connected_nothing_is_asked_any_more() {
        let dir = tempfile::tempdir().unwrap();
        let mgr = Manager::new(crate::config::Config {
            log_path: dir.path().join("log"),
            state_path: dir.path().join("hosts.json"),
            managed_dir: dir.path().join("managed.d"),
            probing: false,
            use_resolved: false,
            apply_network: false,
            ..Default::default()
        })
        .unwrap();
        let name = mgr
            .add_tunnel(&HashMap::from([
                ("display_name".to_owned(), "Initech".to_owned()),
                ("gateway".to_owned(), "vpn.initech.example".to_owned()),
                ("protocol".to_owned(), "anyconnect".to_owned()),
            ]))
            .unwrap();
        let (answers, _heard) = tokio::sync::mpsc::unbounded_channel();
        let page = Some("http://198.51.100.10:8080/sign-in?cid=1".to_owned());
        mgr.ask(
            &name,
            (crate::openvpn::AskKind::Browser, String::new(), page, false),
            &answers,
        );
        assert!(mgr.asking(&name).is_some(), "the browser's question");
        mgr.set_state(&name, TunnelState::Connected, false);
        assert!(mgr.asking(&name).is_none(), "connected, yet still asking");
    }
}
