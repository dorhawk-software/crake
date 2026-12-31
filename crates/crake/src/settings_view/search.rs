//! Search both section vocabulary and the words on individual controls.
use super::*;

impl Section {
    pub(super) fn initial_examples(self) -> std::collections::HashSet<Titled> {
        std::env::var("CRAKE_HINT")
            .ok()
            .and_then(|h| Titled::named(&h))
            .or_else(|| self.example())
            .into_iter()
            .collect()
    }

    pub(super) fn hit(self, query: &str) -> Option<Option<Titled>> {
        let query = query.to_lowercase();
        if query.trim().is_empty() {
            return Some(None);
        }
        let matches = |text: &str| {
            query
                .split_whitespace()
                .all(|word| text.to_lowercase().contains(word))
        };
        if let Some(setting) = self.settings().iter().find(|setting| {
            matches(setting.title())
                && (**setting != Titled::NewVersion || general::version_check_available())
        }) {
            return Some(Some(*setting));
        }
        let (title, lede, _) = self.info();
        matches(&format!("{title} {lede} {}", self.keywords())).then_some(None)
    }

    fn keywords(self) -> &'static str {
        match self {
            Self::Tunnels => "order gateway priority edit new remove",
            Self::General => {
                "start login log in notification sound bird tray version appearance dark light updates"
            }
            Self::Learning => {
                "wait direct answer faster order forget hosts pinned never send routing route exceptions"
            }
            Self::Names => "dns private internal domain unknown name lookup provider",
            Self::Privacy => {
                "retention hide clear history names addresses sharing copy helpdesk redact"
            }
            Self::Managed => "policy rules managed scope",
            Self::Diagnostics => "report problems troubleshooting helpdesk",
            Self::About => "source github website",
        }
    }

    fn settings(self) -> &'static [Titled] {
        use Titled::*;
        match self {
            Self::General => &[
                StartAtLogin,
                LeftOn,
                Bird,
                RoutesAHost,
                Appearance,
                NewVersion,
            ],
            Self::Learning => &[DirectWait, TwoAnswer, ForgetUnused, Never],
            Self::Names => &[KeepPrivate, FindUnknown],
            Self::Privacy => &[HideNames, KeepLog],
            _ => &[],
        }
    }

    pub(super) fn example(self) -> Option<Titled> {
        match self {
            Self::Learning => Some(Titled::DirectWait),
            Self::Names => Some(Titled::KeepPrivate),
            Self::Privacy => Some(Titled::HideNames),
            _ => None,
        }
    }
}

impl Settings {
    pub(super) fn focus_match(&self, setting: Titled, control: Stateful<Div>) -> Stateful<Div> {
        control.when(self.found == Some(setting), |b| b.track_focus(&self.target))
    }

    pub(super) fn find(&mut self, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(event, InputEvent::PressEnter { .. }) {
            let query = self.search.read(cx).value();
            if let Some((section, hit)) = Section::ALL
                .into_iter()
                .find_map(|s| s.hit(&query).map(|h| (s, h)))
            {
                self.visit(section, hit, window, cx);
            }
        }
        cx.notify();
    }
    pub(super) fn visit(
        &mut self,
        section: Section,
        hit: Option<Titled>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.section == Section::Diagnostics && section != self.section {
            self.report.left();
        }
        self.section = section;
        self.found = hit;
        self.sample_report = false;
        self.peeks.clear();
        self.hints = hit
            .filter(|key| key.help().is_some())
            .or_else(|| section.example())
            .into_iter()
            .collect();
        self.open_select = None;
        self.confirm_clear = false;
        self.removing = None;
        self.search
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.scroll.set_offset(Default::default());
        if hit == Some(Titled::Never) {
            self.never_input
                .update(cx, |field, cx| field.focus(window, cx));
        } else if hit.is_some() {
            window.focus(&self.target, cx);
        } else {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }
}
