//! Tunnels added in the app: add, change, remove, and their fields for
//! editing.

use super::*;

/// A tunnel being removed gets 15 s to log off, looked at this often.
const LOGOFF_POLLS: u32 = 150;
const LOGOFF_POLL: Duration = Duration::from_millis(100);

impl Manager {
    /// The tunnels added in the app, as they stand.
    pub(super) fn own_tunnels(&self) -> Vec<crate::own::OwnTunnel> {
        let map = self.tunnels.lock().unwrap();
        let mut v: Vec<(usize, crate::own::OwnTunnel)> = map
            .values()
            .filter_map(|e| Some((e.index, e.config.own.clone()?)))
            .collect();
        v.sort_by_key(|(i, _)| *i);
        v.into_iter().map(|(_, o)| o).collect()
    }

    pub(super) fn save_own(&self) {
        crate::own::save(
            &crate::own::path_for(&self.cfg.state_path),
            &self.own_tunnels(),
        );
    }

    /// New tunnel: add one of the user's own. Returns its name.
    pub fn add_tunnel(&self, fields: &HashMap<String, String>) -> Result<String> {
        let name = {
            let map = self.tunnels.lock().unwrap();
            let taken: Vec<String> = map.keys().cloned().collect();
            crate::own::name_for(
                fields.get("display_name").map_or("", |s| s.as_str()),
                &taken,
            )
        };
        let mut fields = fields.clone();
        let profile = take_profile(&mut fields, true)?;
        let secret = take_secret(&mut fields, None)?;
        let own = crate::own::OwnTunnel::from_map(&name, &fields)?.with_secret(secret.as_ref());
        if let Some(text) = &profile {
            self.keep_profile(&name, text)?;
        }
        if let Some(secret) = &secret {
            self.keep_secret(&name, secret)?;
        }
        {
            let mut map = self.tunnels.lock().unwrap();
            if map.len() >= crate::routing::MAX_TUNNELS {
                bail!("Crake can hold {} tunnels.", crate::routing::MAX_TUNNELS);
            }
            // Its own mark, rule and table: the first index nobody uses.
            let used: Vec<usize> = map.values().map(|e| e.index).collect();
            let index = (0..).find(|i| !used.contains(i)).unwrap_or(0);
            map.insert(name.clone(), Entry::new(own.to_config(), index));
        }
        self.save_own();
        let _ = self.changes.send(name.clone());
        self.log.system(
            Some(&name),
            format!("Added {}.", own.display_name),
            Some(format!("{} at {}.", own.protocol.as_str(), own.gateway)),
        );
        // In the trace too: a scenario on Windows once never saw its tunnel
        // added, and nothing said whether craked had (2026-12-04).
        tracing::debug!(tunnel = name, "added from the app");
        Ok(name)
    }

    /// Edit one of the user's own tunnels. Sign-in changes apply the next
    /// time it connects; what may go through it, at once.
    pub async fn update_tunnel(&self, name: &str, fields: &HashMap<String, String>) -> Result<()> {
        // Whose it is first: IT's tunnel edited with fields that aren't
        // whole was refused for its fields ("The gateway is a name or an
        // address…"), not for being IT's (the scenario suite, 2026-10-20).
        {
            let map = self.tunnels.lock().unwrap();
            let e = map
                .get(name)
                .ok_or_else(|| anyhow!("no tunnel named {name}"))?;
            if e.config.own.is_none() {
                bail!(
                    "{} isn't one you added here, so it can't be changed here.",
                    e.config.display()
                );
            }
        }
        let mut fields = fields.clone();
        let profile = take_profile(&mut fields, false)?;
        let kept =
            crate::ipsec::Secret::read(&crate::ipsec::secret_path(&self.cfg.state_path, name)).ok();
        let secret = take_secret(&mut fields, kept.as_ref())?;
        let own = crate::own::OwnTunnel::from_map(name, &fields)?.with_secret(secret.as_ref());
        let left_out = self.excepted(name);
        let (was, routed, moved) = {
            let mut map = self.tunnels.lock().unwrap();
            let e = map
                .get_mut(name)
                .ok_or_else(|| anyhow!("no tunnel named {name}"))?;
            // From OpenVPN 3 to Crake's own OpenVPN (7i): not under a
            // session that runs.
            let moved = e.config.protocol == crate::config::Protocol::Openvpn3
                && own.protocol == crate::config::Protocol::Openvpn;
            if moved && !matches!(e.state, TunnelState::Off | TunnelState::Trouble) {
                bail!(
                    "Switch {} off first: it runs on OpenVPN 3 now.",
                    e.config.display()
                );
            }
            let was = e.config.learning();
            e.generation = Arc::new(());
            e.config = own.to_config();
            e.attached = None;
            (was, e.routed, moved)
        };
        if let Some(text) = &profile {
            self.keep_profile(name, text)?;
        }
        if let Some(secret) = &secret {
            self.keep_secret(name, secret)?;
            // Back to a key: a certificate trusted before means nothing.
            if secret.key.is_some() {
                let _ = std::fs::remove_file(crate::ipsec::pin_path(&self.cfg.state_path, name));
            }
        }
        self.save_own();
        if left_out != own.excepted() {
            self.excepted_changed(name, &left_out).await?;
        }
        // A new scope or a full tunnel: rebuild its routing now.
        if routed && was != own.learning() {
            let info = self
                .tunnels
                .lock()
                .unwrap()
                .get(name)
                .and_then(|e| e.info.clone());
            if let Some(info) = info {
                self.apply_routing(name, &own.display_name, &info).await?;
                self.update_listed().await;
                // What failed, or went direct, before the change: until
                // 2026-12-31 the system kept its "no such name" for as long
                // as public DNS said, minutes after the name was back.
                self.resolved.flush().await;
            }
            // Tried before the change, when it might not go through:
            // until 2026-12-31 it wasn't tried again for ten minutes.
            self.probed.lock().unwrap().clear();
        }
        let _ = self.changes.send(name.to_owned());
        if moved {
            self.log.system(
                Some(name),
                format!("{} now runs on Crake\u{2019}s own OpenVPN.", own.display_name),
                Some(
                    "Its profile was copied from OpenVPN 3, which keeps its own. Your sign-in is asked again the first time."
                        .into(),
                ),
            );
        } else {
            self.log
                .system(Some(name), format!("Changed {}.", own.display_name), None);
        }
        Ok(())
    }

    /// Remove one of the user's own tunnels: switched off first, its hosts
    /// forgotten. The log keeps its history.
    pub async fn remove_tunnel(&self, name: &str) -> Result<()> {
        let label = {
            let map = self.tunnels.lock().unwrap();
            let e = map
                .get(name)
                .ok_or_else(|| anyhow!("no tunnel named {name}"))?;
            if e.config.own.is_none() {
                bail!(
                    "{} isn't one you added here, so it can't be removed here.",
                    e.config.display()
                );
            }
            e.config.display().to_owned()
        };
        // Off first: log off, so no session is left behind on the gateway.
        let stop = self.tunnels.lock().unwrap().get_mut(name).and_then(|e| {
            e.session = None;
            e.stop.take()
        });
        if let Some(tx) = stop {
            let _ = tx.send(Stop::LogOff);
        }
        let asked = std::time::Instant::now();
        for _ in 0..LOGOFF_POLLS {
            let running = self
                .tunnels
                .lock()
                .unwrap()
                .get(name)
                .is_some_and(|e| e.running);
            if !running {
                break;
            }
            tokio::time::sleep(LOGOFF_POLL).await;
        }
        if self
            .tunnels
            .lock()
            .unwrap()
            .get(name)
            .is_some_and(|e| e.running)
        {
            bail!("{label} didn't switch off. Try again in a moment.");
        }
        // A slow one says how slow (CI run 47547346530: over 5 s on Windows).
        tracing::debug!(tunnel = name, "removed: off after {:?}", asked.elapsed());
        self.hosts.lock().unwrap().edit(|store| {
            store.tunnels.remove(name);
            Ok(())
        })?;
        self.tunnels.lock().unwrap().remove(name);
        let _ = std::fs::remove_file(crate::openvpn::profile_path(&self.cfg.state_path, name));
        let _ = std::fs::remove_file(crate::ipsec::secret_path(&self.cfg.state_path, name));
        let _ = std::fs::remove_file(crate::ipsec::pin_path(&self.cfg.state_path, name));
        {
            let mut settings = self.settings.lock().unwrap();
            settings.order.retain(|n| n != name);
            settings.save(&crate::settings::path_for(&self.cfg.state_path));
        }
        self.save_own();
        self.update_hush().await;
        let _ = self.changes.send(name.to_owned());
        self.log.system(
            Some(name),
            format!("Removed {label}."),
            Some("What Crake learned for it went too.".into()),
        );
        Ok(())
    }

    /// An IPsec tunnel's gateway key and identity: root's only.
    fn keep_secret(&self, name: &str, secret: &crate::ipsec::Secret) -> Result<()> {
        let path = crate::ipsec::secret_path(&self.cfg.state_path, name);
        keep_private(&path, &serde_json::to_string(secret)?)
    }

    /// An OpenVPN tunnel's profile, as the user gave it (read again, against
    /// what may run, each time it starts): root's only.
    fn keep_profile(&self, name: &str, text: &str) -> Result<()> {
        let path = crate::openvpn::profile_path(&self.cfg.state_path, name);
        keep_private(&path, text)
    }
}

/// `text` in a file of root's only, its folder too.
fn keep_private(path: &std::path::Path, text: &str) -> Result<()> {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        crate::sys::create_private_dir(dir).with_context(|| format!("making {}", dir.display()))?;
    }
    let mut f =
        crate::sys::create_private(path).with_context(|| format!("writing {}", path.display()))?;
    f.write_all(text.as_bytes())?;
    Ok(())
}

impl Manager {
    /// One of the user's own tunnels in text form, for editing.
    pub fn own_fields(&self, name: &str) -> Option<BTreeMap<String, String>> {
        let map = self.tunnels.lock().unwrap();
        Some(map.get(name)?.config.own.as_ref()?.to_map())
    }
}

/// An OpenVPN tunnel's profile from AddTunnel's fields (needed when adding,
/// optional when changing one), checked; its gateway is the one it names.
fn take_profile(fields: &mut HashMap<String, String>, adding: bool) -> Result<Option<String>> {
    let openvpn = fields.get("protocol").map(String::as_str) == Some("openvpn");
    let text = fields.remove("profile").filter(|t| !t.trim().is_empty());
    if !openvpn {
        return Ok(None);
    }
    let Some(text) = text else {
        if adding {
            bail!("An OpenVPN tunnel needs its profile (a .ovpn file).");
        }
        return Ok(None);
    };
    let profile = crate::openvpn::profile::check(&text).map_err(anyhow::Error::msg)?;
    fields.insert("gateway".into(), profile.remote);
    Ok(Some(text))
}

/// An IPsec tunnel's gateway proof and identity from AddTunnel's fields,
/// never kept with the rest of the tunnel. `gateway_proof` is "key" (the
/// default) or "certificate" (design/proposals/ipsec-certificates.html,
/// 1); a field left out when changing a tunnel keeps what `kept` has (the
/// key, IT's authority, the identity), and an empty one clears it.
fn take_secret(
    fields: &mut HashMap<String, String>,
    kept: Option<&crate::ipsec::Secret>,
) -> Result<Option<crate::ipsec::Secret>> {
    let ipsec = fields.get("protocol").map(String::as_str) == Some("ipsec");
    let key = fields
        .remove("gateway_key")
        .filter(|k| !k.trim().is_empty());
    let id = fields.remove("gateway_id");
    let proof = fields.remove("gateway_proof");
    let ca = fields.remove("gateway_ca");
    if !ipsec {
        return Ok(None);
    }
    let id = id.or_else(|| kept.and_then(|k| k.gateway_id.clone()));
    let certificate = match proof.as_deref() {
        Some("certificate") => true,
        Some("key") => false,
        Some(other) => bail!("{other:?} isn't how a gateway proves itself (key or certificate)."),
        None => key.is_none() && kept.is_some_and(|k| k.key.is_none()),
    };
    if certificate {
        let ca = ca.or_else(|| kept.and_then(|k| k.ca.clone()));
        return crate::ipsec::Secret::certificate(id.as_deref(), ca.as_deref()).map(Some);
    }
    let Some(key) = key.or_else(|| kept.and_then(|k| k.key.clone())) else {
        bail!("An IPsec tunnel needs the gateway\u{2019}s key (its pre-shared key).");
    };
    crate::ipsec::Secret::from_fields(&key, id.as_deref()).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipsec::Secret;

    fn ipsec(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        let mut f: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        f.insert("protocol".into(), "ipsec".into());
        f
    }

    const CA: &str = "-----BEGIN CERTIFICATE-----\nMIIB\n-----END CERTIFICATE-----";

    #[test]
    fn a_new_tunnel_needs_a_key_or_says_it_has_a_certificate() {
        assert!(take_secret(&mut ipsec(&[]), None).is_err());
        let s = take_secret(&mut ipsec(&[("gateway_key", "k")]), None)
            .unwrap()
            .unwrap();
        assert_eq!(s.key.as_deref(), Some("k"));
        let mut f = ipsec(&[("gateway_proof", "certificate"), ("gateway_ca", CA)]);
        let s = take_secret(&mut f, None).unwrap().unwrap();
        assert_eq!((s.key, s.ca.as_deref()), (None, Some(CA)));
        assert!(!f.contains_key("gateway_ca"), "never kept with the tunnel");
        assert!(take_secret(&mut ipsec(&[("gateway_proof", "magic")]), None).is_err());
    }

    #[test]
    fn a_change_keeps_what_it_leaves_out() {
        let key = Secret::from_fields("k", Some("vpn.acme.example")).unwrap();
        // The key and identity stay when neither is given.
        let s = take_secret(&mut ipsec(&[]), Some(&key)).unwrap().unwrap();
        assert_eq!(s, key);
        // Switched to a certificate: the key goes, the identity stays.
        let mut f = ipsec(&[("gateway_proof", "certificate")]);
        let s = take_secret(&mut f, Some(&key)).unwrap().unwrap();
        assert_eq!(s.key, None);
        assert_eq!(s.gateway_id.as_deref(), Some("vpn.acme.example"));
        // A certificate tunnel keeps IT's authority, and its proof.
        let cert = Secret::certificate(None, Some(CA)).unwrap();
        let s = take_secret(&mut ipsec(&[]), Some(&cert)).unwrap().unwrap();
        assert_eq!(s, cert);
        // An empty authority clears it: the system's are trusted again.
        let s = take_secret(&mut ipsec(&[("gateway_ca", "")]), Some(&cert))
            .unwrap()
            .unwrap();
        assert_eq!(s.ca, None);
        // Back to a key: one is needed.
        assert!(take_secret(&mut ipsec(&[("gateway_proof", "key")]), Some(&cert)).is_err());
    }

    #[test]
    fn other_protocols_have_no_secret() {
        let mut f: HashMap<String, String> =
            [("protocol".to_owned(), "anyconnect".to_owned())].into();
        f.insert("gateway_key".into(), "k".into());
        assert_eq!(take_secret(&mut f, None).unwrap(), None);
        assert!(!f.contains_key("gateway_key"));
    }
}
