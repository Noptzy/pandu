use pandu_domain::approval::{ApprovalRepository, StatusFilter};

use crate::approval::error::ApprovalError;
use crate::approval::views::ApprovalView;
use crate::auth::owner::AuthenticatedOwner;

pub struct ListApprovalsUseCase<R> {
    approvals: R,
}

impl<R: ApprovalRepository> ListApprovalsUseCase<R> {
    pub const fn new(approvals: R) -> Self {
        Self { approvals }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        status: Option<&str>,
    ) -> Result<Vec<ApprovalView>, ApprovalError> {
        let filter = StatusFilter::parse(status)?;
        let records = self.approvals.list(owner.business_id, filter).await?;
        Ok(records.iter().map(ApprovalView::new).collect())
    }
}
