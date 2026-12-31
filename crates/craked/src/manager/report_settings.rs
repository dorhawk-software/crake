//! How Crake is set, in a report: Settings as its window names them, and
//! what each tunnel takes. Until 0.19.1 a report said neither, and "Find
//! unknown names through your tunnels" switched off took an evening to
//! find.

use std::fmt::Display;

use crake_proto::report::Part;
use crake_proto::setting_names::Setting;

use super::{Entry, Manager};
use crate::config::TunnelConfig;
use crate::policy::Learning;
use crate::settings::{Both, Settings};

const TITLE: &str = "How Crake is set (Settings; each tunnel)";

/// The part's lines, as they're said.
#[derive(Default)]
struct Said {
    text: String,
}

impl Said {
    fn line(&mut self, what: impl Display, is: impl Display) {
        self.text += &format!("{what}: {is}\n");
    }

    fn setting(&mut self, setting: Setting, is: impl Display) {
        self.line(setting.name(), is);
    }

    fn switch(&mut self, setting: Setting, on: bool) {
        self.setting(setting, if on { "on" } else { "off" });
    }

    fn settings(&mut self, settings: &Settings) {
        self.switch(Setting::FindUnknown, settings.ask_unknown);
        self.switch(Setting::KeepPrivate, settings.keep_private);
        let seconds = settings.probe_wait_secs;
        self.setting(Setting::DirectWait, format_args!("{seconds} s"));
        let both = match settings.both {
            Both::Ask => "ask me",
            Both::Faster => "faster",
            Both::First => "first in order",
        };
        self.setting(Setting::TwoAnswer, both);
        match settings.forget_after_days {
            Some(days) => self.setting(Setting::ForgetUnused, format_args!("{days} days")),
            None => self.setting(Setting::ForgetUnused, "never"),
        }
        if settings.never.is_empty() {
            self.setting(Setting::Never, "nothing");
        } else {
            self.setting(Setting::Never, settings.never.join(", "));
        }
        match settings.log_days {
            Some(days) => self.setting(Setting::KeepLog, format_args!("{days} days")),
            None => self.setting(Setting::KeepLog, "not kept"),
        }
    }
}

/// What goes through a tunnel: the user's choice, or IT's.
fn takes(tunnel: &TunnelConfig) -> String {
    if let Some(it) = &tunnel.managed {
        return it.describe(tunnel.display());
    }
    match (tunnel.learning(), tunnel.asks()) {
        (Learning::FullTunnel, _) => "takes everything".to_owned(),
        (Learning::Only { names, nets, .. }, _) => {
            format!("takes only {}", crate::policy::scope(&names, &nets))
        }
        (Learning::Anything, true) => "asks you first".to_owned(),
        (Learning::Anything, false) => "learns as it goes".to_owned(),
    }
}

impl Manager {
    /// The part; the tunnels in their order.
    pub(super) fn set_part(&self) -> Part {
        let mut said = Said::default();
        said.settings(&self.settings.lock().unwrap());
        if !self.cfg.probing {
            said.line("Trying hosts that don't answer", "off (craked.toml)");
        }
        let map = self.tunnels.lock().unwrap();
        let mut tunnels: Vec<&Entry> = map.values().collect();
        tunnels.sort_by_key(|e| self.rank(&e.config.name, e.index));
        for tunnel in tunnels {
            said.line(tunnel.config.display(), takes(&tunnel.config));
        }
        Part::new(TITLE, said.text.lines().map(str::to_owned))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, Protocol};
    use crate::own::Mode;

    #[test]
    fn settings_are_said_by_the_windows_names() {
        let mut settings = Settings::defaults(&Config::default());
        settings.ask_unknown = false;
        settings.forget_after_days = None;
        settings.never = vec!["*.mybank.example".to_owned()];
        let mut said = Said::default();
        said.settings(&settings);
        let off = "Find unknown names through your tunnels: off\n\
            Keep internal names private: on\n\
            Wait for a direct answer: 3 s\n\
            When two tunnels answer: ask me\n\
            Forget hosts unused for: never\n\
            Never send through a tunnel: *.mybank.example\n\
            Keep the log for: 30 days\n";
        assert_eq!(said.text, off);
        settings.both = Both::Faster;
        settings.log_days = None;
        settings.never.clear();
        let mut said = Said::default();
        said.settings(&settings);
        assert!(said.text.contains("answer: faster\n"), "{}", said.text);
        assert!(said.text.contains("tunnel: nothing\n"), "{}", said.text);
        assert!(said.text.contains("log for: not kept\n"), "{}", said.text);
    }

    /// A tunnel added in the app, in this mode.
    fn added(mode: Mode) -> TunnelConfig {
        let mode = mode.as_str();
        let file = format!(
            "name = 'acme'\ndisplay_name = 'ACME'\ngateway = 'vpn.acme.example'\n\
             protocol = 'anyconnect'\nmode = '{mode}'\nlist = ['*.acme.internal', '10.40.0.0/16']"
        );
        let own: crate::own::OwnTunnel = toml::from_str(&file).unwrap();
        own.to_config()
    }

    #[test]
    fn a_tunnel_says_what_it_takes() {
        assert_eq!(takes(&added(Mode::Learn)), "learns as it goes");
        assert_eq!(takes(&added(Mode::Ask)), "asks you first");
        assert_eq!(takes(&added(Mode::Full)), "takes everything");
        assert_eq!(
            takes(&added(Mode::List)),
            "takes only *.acme.internal and 10.40.0.0/16"
        );
        // One in craked.toml, and IT's.
        let mut its = TunnelConfig::new("acme", "vpn.acme.example", Protocol::Anyconnect);
        assert_eq!(takes(&its), "learns as it goes");
        its.managed = Some(crate::policy::Managed {
            file: "acme.toml".into(),
            organisation: "ACME IT".to_owned(),
            learning: Learning::FullTunnel,
            sign_in: None,
        });
        assert_eq!(
            takes(&its),
            "Full tunnel required by ACME IT. Crake won\u{2019}t learn here."
        );
    }
}
