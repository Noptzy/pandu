use pandu_domain::approval::{Actor, ApprovalRepository};
use pandu_domain::ports::Clock;
use uuid::Uuid;

use crate::approval::action_executor::ActionExecutor;
use crate::approval::error::ApprovalError;
use crate::approval::views::ApprovalView;
use crate::auth::owner::AuthenticatedOwner;

pub struct ApproveApprovalUseCase<R, E, C> {
    approvals: R,
    executor: E,
    clock: C,
}

impl<R: ApprovalRepository, E: ActionExecutor<R::Unit>, C: Clock> ApproveApprovalUseCase<R, E, C> {
    pub const fn new(approvals: R, executor: E, clock: C) -> Self {
        Self {
            approvals,
            executor,
            clock,
        }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        id: Uuid,
    ) -> Result<ApprovalView, ApprovalError> {
        let (mut unit, mut record) = self
            .approvals
            .lock(owner.business_id, id)
            .await?
            .ok_or(ApprovalError::NotFound)?;
        let actor = Actor {
            user_id: owner.user_id,
            business_id: owner.business_id,
        };
        record.approval.approve(actor, self.clock.now())?;
        self.executor
            .execute(&mut unit, actor, record.approval.action())
            .await?;
        record.approval.mark_executed(self.clock.now())?;
        record.decided_by_name = self.approvals.decide(unit, &record.approval).await?;
        Ok(ApprovalView::new(&record))
    }
}
