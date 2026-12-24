use std::sync::Arc;

use pandu_domain::approval::ApprovalAction;

use crate::approval::{ApprovalCatalog, ApprovalView};
use crate::assistant::{ApprovalGate, GateFuture};
use crate::auth::AuthenticatedOwner;

const PENDING: &str = "pending";

pub struct CatalogGate {
    approvals: Arc<dyn ApprovalCatalog>,
}

impl CatalogGate {
    #[must_use]
    pub fn new(approvals: Arc<dyn ApprovalCatalog>) -> Self {
        Self { approvals }
    }
}

impl ApprovalGate for CatalogGate {
    fn pending<'a>(&'a self, owner: &'a AuthenticatedOwner) -> GateFuture<'a, Vec<ApprovalView>> {
        self.approvals.list(owner, Some(PENDING))
    }

    fn request<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        action: ApprovalAction,
    ) -> GateFuture<'a, ApprovalView> {
        self.approvals.request(owner, action)
    }
}
