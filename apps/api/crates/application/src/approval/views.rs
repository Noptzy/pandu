use chrono::{DateTime, Utc};
use pandu_domain::approval::{ActionKind, ApprovalAction, ApprovalRecord, ApprovalStatus, Detail};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalView {
    pub id: Uuid,
    pub kind: ActionKind,
    pub action: ApprovalAction,
    pub status: ApprovalStatus,
    pub title: String,
    pub description: String,
    pub details: Vec<Detail>,
    pub requested_at: DateTime<Utc>,
    pub decided_at: Option<DateTime<Utc>>,
    pub decided_by_name: Option<String>,
}

impl ApprovalView {
    #[must_use]
    pub fn new(record: &ApprovalRecord) -> Self {
        let approval = &record.approval;
        Self {
            id: approval.id(),
            kind: approval.action().kind(),
            action: approval.action().clone(),
            status: approval.status(),
            title: record.summary.title.clone(),
            description: record.summary.description.clone(),
            details: record.summary.details.clone(),
            requested_at: approval.requested_at(),
            decided_at: approval
                .state()
                .decision()
                .map(|decision| decision.decided_at),
            decided_by_name: record.decided_by_name.clone(),
        }
    }
}
