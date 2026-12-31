//! Project the eligible profiles onto the board's two fictional sites.
//! Nothing read from a profile is available to the drawing or its copy.
use super::Model;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Site {
    Acme,
    Bank,
}

impl Site {
    pub fn label(self) -> &'static str {
        match self {
            Self::Acme => "ACME",
            Self::Bank => "Nordbank",
        }
    }
    pub fn other(self) -> Self {
        match self {
            Self::Acme => Self::Bank,
            Self::Bank => Self::Acme,
        }
    }
    pub fn reply(self) -> &'static str {
        match self {
            Self::Acme => "54 ms",
            Self::Bank => "31 ms",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Policy {
    Ask,
    First,
    Faster,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Availability {
    Neither,
    Only(Site),
    Both,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Preview {
    pub first: Site,
    pub on: Availability,
    pub policy: Policy,
    pub single: bool,
    pub many: bool,
}

impl Preview {
    pub fn new(model: &Model, policy: Policy) -> Self {
        let tried = model.try_order();
        // For larger lists, show the first two available routes, filling
        // unused lanes with the earliest off profile. Keep their try order.
        let mut positions: Vec<_> = (0..tried.len()).collect();
        let up = |i: usize| matches!(tried[i].state.as_str(), "connected");
        positions.sort_by_key(|i| !up(*i));
        positions.truncate(2);
        positions.sort_unstable();
        let (first, on) = match positions.as_slice() {
            [] => (Site::Acme, Availability::Neither),
            [i] => (
                Site::Acme,
                if up(*i) {
                    Availability::Only(Site::Acme)
                } else {
                    Availability::Neither
                },
            ),
            [a, b, ..] => {
                // Stable across a reorder; never use the display name or gateway.
                let first = if tried[*a].name < tried[*b].name {
                    Site::Acme
                } else {
                    Site::Bank
                };
                (
                    first,
                    match (up(*a), up(*b)) {
                        (true, true) => Availability::Both,
                        (false, false) => Availability::Neither,
                        (true, false) => Availability::Only(first),
                        (false, true) => Availability::Only(first.other()),
                    },
                )
            }
        };
        Self {
            first,
            on,
            policy,
            single: tried.len() == 1,
            many: tried.len() > 2,
        }
    }

    pub fn winner(self) -> Site {
        if self.policy == Policy::Faster {
            Site::Bank
        } else {
            self.first
        }
    }
}

impl Policy {
    pub fn read(text: &str) -> Self {
        if matches!(text, "faster") {
            Policy::Faster
        } else if matches!(text, "first") {
            Policy::First
        } else {
            Policy::Ask
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Ask => "Ask me",
            Self::Faster => "Use the faster one",
            Self::First => "Use the first in order",
        }
    }

    /// What becomes of a tunnel that answers, under its reply time.
    pub fn outcome_text(self, carries: bool) -> &'static str {
        match (self, carries) {
            (Self::Ask, true) => "used first",
            (Self::Ask, false) => "you can switch",
            (_, true) => "used",
            (_, false) => "not used",
        }
    }
}
