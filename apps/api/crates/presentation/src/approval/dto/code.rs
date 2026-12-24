use pandu_domain::approval::{ActionKind, ApprovalStatus};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActionKindCode {
    SaveWatchlist,
    SaveProductionPlan,
    DeleteDuplicateSales,
}

impl From<ActionKind> for ActionKindCode {
    fn from(kind: ActionKind) -> Self {
        match kind {
            ActionKind::SaveWatchlist => Self::SaveWatchlist,
            ActionKind::SaveProductionPlan => Self::SaveProductionPlan,
            ActionKind::DeleteDuplicateSales => Self::DeleteDuplicateSales,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatusCode {
    Pending,
    Approved,
    Rejected,
}

impl From<ApprovalStatus> for ApprovalStatusCode {
    fn from(status: ApprovalStatus) -> Self {
        match status {
            ApprovalStatus::Pending => Self::Pending,
            ApprovalStatus::Approved => Self::Approved,
            ApprovalStatus::Rejected => Self::Rejected,
        }
    }
}
