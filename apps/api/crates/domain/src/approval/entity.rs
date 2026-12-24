use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::action::{ActionError, ApprovalAction};
use super::status::{ApprovalState, ApprovalStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approval {
    id: Uuid,
    business_id: Uuid,
    action: ApprovalAction,
    requested_at: DateTime<Utc>,
    pub(super) state: ApprovalState,
}

impl Approval {
    pub fn request(
        id: Uuid,
        business_id: Uuid,
        action: ApprovalAction,
        requested_at: DateTime<Utc>,
    ) -> Result<Self, ActionError> {
        action.validate()?;
        Ok(Self::restore(
            id,
            business_id,
            action,
            requested_at,
            ApprovalState::Pending,
        ))
    }

    #[must_use]
    pub fn restore(
        id: Uuid,
        business_id: Uuid,
        action: ApprovalAction,
        requested_at: DateTime<Utc>,
        state: ApprovalState,
    ) -> Self {
        Self {
            id,
            business_id,
            action,
            requested_at,
            state,
        }
    }

    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    #[must_use]
    pub const fn business_id(&self) -> Uuid {
        self.business_id
    }

    #[must_use]
    pub const fn action(&self) -> &ApprovalAction {
        &self.action
    }

    #[must_use]
    pub const fn requested_at(&self) -> DateTime<Utc> {
        self.requested_at
    }

    #[must_use]
    pub const fn state(&self) -> &ApprovalState {
        &self.state
    }

    #[must_use]
    pub const fn status(&self) -> ApprovalStatus {
        self.state.status()
    }
}
