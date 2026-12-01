//! Settings a report says, by the names Settings shows.

/// One of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    DirectWait,
    TwoAnswer,
    ForgetUnused,
    Never,
    FindUnknown,
    KeepPrivate,
    KeepLog,
}

impl Setting {
    // practices-allow simple: an enum's names, an arm each
    pub const fn name(self) -> &'static str {
        match self {
            Self::DirectWait => "Wait for a direct answer",
            Self::TwoAnswer => "When two tunnels answer",
            Self::ForgetUnused => "Forget hosts unused for",
            Self::Never => "Never send through a tunnel",
            Self::FindUnknown => "Find unknown names through your tunnels",
            Self::KeepPrivate => "Keep internal names private",
            Self::KeepLog => "Keep the log for",
        }
    }
}
