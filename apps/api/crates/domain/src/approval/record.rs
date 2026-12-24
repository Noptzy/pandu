use thiserror::Error;

use super::entity::Approval;
use super::summary::ActionSummary;

pub const APPROVAL_LIST_LIMIT: u64 = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRecord {
    pub approval: Approval,
    pub summary: ActionSummary,
    pub decided_by_name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusFilter {
    All,
    Pending,
    Decided,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("status persetujuan {0} tidak dikenal")]
pub struct UnknownStatusFilter(pub String);

impl StatusFilter {
    pub fn parse(raw: Option<&str>) -> Result<Self, UnknownStatusFilter> {
        match raw {
            None => Ok(Self::All),
            Some("pending") => Ok(Self::Pending),
            Some("decided") => Ok(Self::Decided),
            Some(other) => Err(UnknownStatusFilter(other.to_owned())),
        }
    }
}
