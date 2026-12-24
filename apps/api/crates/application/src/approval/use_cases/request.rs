use pandu_domain::approval::{Approval, ApprovalAction, ApprovalRecord, ApprovalRepository};
use pandu_domain::ports::Clock;
use uuid::Uuid;

use crate::approval::action_executor::ActionExecutor;
use crate::approval::error::ApprovalError;
use crate::approval::views::ApprovalView;
use crate::auth::owner::AuthenticatedOwner;

pub struct RequestApprovalUseCase<R, E, C> {
    approvals: R,
    executor: E,
    clock: C,
}

impl<R: ApprovalRepository, E: ActionExecutor<R::Unit>, C: Clock> RequestApprovalUseCase<R, E, C> {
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
        action: ApprovalAction,
    ) -> Result<ApprovalView, ApprovalError> {
        let approval =
            Approval::request(Uuid::now_v7(), owner.business_id, action, self.clock.now())?;
        let summary = self
            .executor
            .describe(owner.business_id, approval.action())
            .await?;
        let record = ApprovalRecord {
            approval,
            summary,
            decided_by_name: None,
        };
        self.approvals.insert(&record).await?;
        Ok(ApprovalView::new(&record))
    }
}
