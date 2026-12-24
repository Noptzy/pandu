use pandu_domain::approval::{Actor, ApprovalRepository};
use pandu_domain::ports::Clock;
use uuid::Uuid;

use crate::approval::error::ApprovalError;
use crate::approval::views::ApprovalView;
use crate::auth::owner::AuthenticatedOwner;

pub struct RejectApprovalUseCase<R, C> {
    approvals: R,
    clock: C,
}

impl<R: ApprovalRepository, C: Clock> RejectApprovalUseCase<R, C> {
    pub const fn new(approvals: R, clock: C) -> Self {
        Self { approvals, clock }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        id: Uuid,
    ) -> Result<ApprovalView, ApprovalError> {
        let (unit, mut record) = self
            .approvals
            .lock(owner.business_id, id)
            .await?
            .ok_or(ApprovalError::NotFound)?;
        let actor = Actor {
            user_id: owner.user_id,
            business_id: owner.business_id,
        };
        record.approval.reject(actor, self.clock.now())?;
        record.decided_by_name = self.approvals.decide(unit, &record.approval).await?;
        Ok(ApprovalView::new(&record))
    }
}
