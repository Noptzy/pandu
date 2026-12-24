use chrono::{DateTime, Utc};
use thiserror::Error;
use uuid::Uuid;

use super::entity::Approval;
use super::status::{ApprovalState, ApprovalStatus, Decision};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Actor {
    pub user_id: Uuid,
    pub business_id: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum TransitionError {
    #[error("pengambil keputusan bukan bagian dari usaha pemilik permintaan ini")]
    ForeignBusiness,
    #[error("permintaan sudah {0} dan tidak bisa diputuskan lagi")]
    NotPending(ApprovalStatus),
    #[error("permintaan berstatus {0}, belum disetujui sehingga aksinya tidak boleh dijalankan")]
    NotApproved(ApprovalStatus),
    #[error("aksi permintaan ini sudah dijalankan")]
    AlreadyExecuted,
}

impl Approval {
    pub fn approve(&mut self, actor: Actor, at: DateTime<Utc>) -> Result<(), TransitionError> {
        let decision = self.decision_by(actor, at)?;
        self.state = ApprovalState::Approved {
            decision,
            executed_at: None,
        };
        Ok(())
    }

    pub fn reject(&mut self, actor: Actor, at: DateTime<Utc>) -> Result<(), TransitionError> {
        let decision = self.decision_by(actor, at)?;
        self.state = ApprovalState::Rejected { decision };
        Ok(())
    }

    pub fn mark_executed(&mut self, at: DateTime<Utc>) -> Result<(), TransitionError> {
        match &mut self.state {
            ApprovalState::Approved { executed_at, .. } if executed_at.is_none() => {
                *executed_at = Some(at);
                Ok(())
            }
            ApprovalState::Approved { .. } => Err(TransitionError::AlreadyExecuted),
            ApprovalState::Pending | ApprovalState::Rejected { .. } => {
                Err(TransitionError::NotApproved(self.state.status()))
            }
        }
    }

    fn decision_by(&self, actor: Actor, at: DateTime<Utc>) -> Result<Decision, TransitionError> {
        if actor.business_id != self.business_id() {
            return Err(TransitionError::ForeignBusiness);
        }
        match self.state {
            ApprovalState::Pending => Ok(Decision {
                decided_by: actor.user_id,
                decided_at: at,
            }),
            _ => Err(TransitionError::NotPending(self.status())),
        }
    }
}
