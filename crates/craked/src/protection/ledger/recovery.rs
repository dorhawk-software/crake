//! Going on after the records were lost, with what could still be found.

use super::super::Refused;
use super::super::disk::Kept;
use super::{Approval, Authority, Moment, approved};

/// What survived, for the person to see. It is never all there was: what is
/// missing can't be listed, only said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct Recovery {
    made: Moment,
    pub surviving: Vec<Kept>,
    pub needs_administrator: bool,
}

impl Authority {
    pub fn recovery(&self) -> Result<Recovery, Refused> {
        if !self.lost {
            return Err(Refused::NotLost);
        }
        let surviving = self.kept();
        if surviving.is_empty() {
            return Err(Refused::NothingSurvived);
        }
        let its = surviving.iter().any(|k| k.managed);
        Ok(Recovery {
            made: self.now,
            surviving,
            needs_administrator: its || self.its_unread,
        })
    }

    /// The person agreed to go on with exactly this.
    pub fn recover(
        &mut self,
        recovery: &Recovery,
        approval: Option<&Approval<Recovery>>,
    ) -> Result<(), Refused> {
        if !self.lost {
            return Err(Refused::NotLost);
        }
        if recovery.made != self.now {
            return Err(Refused::Stale);
        }
        approved(recovery.needs_administrator, recovery, approval)?;
        self.lost = false;
        self.changed();
        Ok(())
    }
}
