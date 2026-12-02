//! The day a star changed (the user, 2026-12-02, for 0.20.0): until then
//! `*.acme.example` took every name under acme.example, at any depth; now a
//! `*` is one part and `**` any number of parts (`pattern`). What the
//! person wrote before (things added by hand, the never list, "Only what I
//! list") is rewritten once, `*.x` to `**.x`, so it keeps taking what it
//! took, and x itself too. IT's files aren't Crake's to rewrite: their
//! `*.x` means one part from now on, as the user decided ("we can rewrite
//! it all").

use std::path::Path;

use crate::added::What;
use crate::config::Config;
use crate::hosts::HostStore;
use crate::pattern::Pattern;
use crate::settings::Settings;

/// Next to the host store: there once everything was rewritten.
const DONE: &str = "stars-rewritten";

/// Rewrites what the person wrote, once; a new install has nothing to.
pub fn rewrite_once(cfg: &Config) {
    let done = cfg.state_path.with_file_name(DONE);
    if done.exists() {
        return;
    }
    let changed = hosts(&cfg.state_path) + never(cfg) + lists(&cfg.state_path);
    if changed > 0 {
        tracing::info!("{changed} entries written with *. now say **. (a * is one part)");
    }
    if let Err(e) = std::fs::write(&done, "*.x was rewritten as **.x (Crake 0.20.0)\n") {
        tracing::warn!("{}: {e}", done.display());
    }
}

/// IT's profiles that still say `*.x`: one line each in the log at start,
/// with what IT can write instead (the user, 2026-12-02: "Log it once").
pub fn tell_of_it(cfg: &Config, log: &crate::log::Log) {
    for t in &cfg.tunnels {
        let Some(managed) = &t.managed else { continue };
        let org = &managed.organisation;
        for p in managed.one_part_now() {
            let d = p.domain();
            log.system(
                Some(&t.name),
                format!(
                    "{org}\u{2019}s profile for {} says {p}, which now takes one part of a name: \
                     names like api.{d}, not eu.api.{d}. For every name under {d}, {org} can \
                     write **.{d}.",
                    t.display()
                ),
                None,
            );
        }
    }
}

/// `*.x` as `**.x`; anything else as it is.
fn deeper(text: &str) -> Option<String> {
    let rest = text.strip_prefix("*.")?;
    Some(format!("**.{rest}"))
}

/// What was added by hand.
fn hosts(state_path: &Path) -> usize {
    let mut store = HostStore::load(state_path);
    let mut changed = 0;
    for added in store.tunnels.values_mut().flat_map(|t| t.added.iter_mut()) {
        let new = deeper(&added.what.to_string()).and_then(|t| Pattern::new(&t).ok());
        if let Some(pattern) = new {
            added.what = What::Like(pattern);
            changed += 1;
        }
    }
    if changed > 0 {
        store.save();
    }
    changed
}

/// The list of what never goes through a tunnel.
fn never(cfg: &Config) -> usize {
    let path = crate::settings::path_for(&cfg.state_path);
    if !path.exists() {
        return 0;
    }
    let mut settings = Settings::load(&path, cfg);
    let changed = rewrite(&mut settings.never);
    if changed > 0 {
        settings.save(&path);
    }
    changed
}

/// Each tunnel's "Only what I list".
fn lists(state_path: &Path) -> usize {
    let path = crate::own::path_for(state_path);
    let mut tunnels = crate::own::load(&path);
    let changed = tunnels.iter_mut().map(|t| rewrite(&mut t.list)).sum();
    if changed > 0 {
        crate::own::save(&path, &tunnels);
    }
    changed
}

fn rewrite(list: &mut [String]) -> usize {
    let mut changed = 0;
    for item in list {
        if let Some(new) = deeper(item) {
            *item = new;
            changed += 1;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_star_in_front_is_made_two() {
        assert_eq!(deeper("*.acme.example").as_deref(), Some("**.acme.example"));
        assert_eq!(
            deeper("*.*ppt*.acme.example").as_deref(),
            Some("**.*ppt*.acme.example")
        );
        for kept in ["**.acme.example", "*ppt*.acme.example", "acme.example"] {
            assert_eq!(deeper(kept), None, "{kept}");
        }
    }
}
