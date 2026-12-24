use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
}

impl ApprovalStatus {
    pub const ALL: [Self; 3] = [Self::Pending, Self::Approved, Self::Rejected];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
        }
    }
}

impl fmt::Display for ApprovalStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Pending => "menunggu",
            Self::Approved => "disetujui",
            Self::Rejected => "ditolak",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("status persetujuan {0:?} tidak dikenal")]
pub struct UnknownStatus(pub String);

impl FromStr for ApprovalStatus {
    type Err = UnknownStatus;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|status| status.as_str() == value)
            .ok_or_else(|| UnknownStatus(value.to_owned()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decision {
    pub decided_by: Uuid,
    pub decided_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalState {
    Pending,
    Approved {
        decision: Decision,
        executed_at: Option<DateTime<Utc>>,
    },
    Rejected {
        decision: Decision,
    },
}

impl ApprovalState {
    #[must_use]
    pub const fn status(&self) -> ApprovalStatus {
        match self {
            Self::Pending => ApprovalStatus::Pending,
            Self::Approved { .. } => ApprovalStatus::Approved,
            Self::Rejected { .. } => ApprovalStatus::Rejected,
        }
    }

    #[must_use]
    pub const fn decision(&self) -> Option<Decision> {
        match self {
            Self::Pending => None,
            Self::Approved { decision, .. } | Self::Rejected { decision } => Some(*decision),
        }
    }

    #[must_use]
    pub const fn executed_at(&self) -> Option<DateTime<Utc>> {
        match self {
            Self::Approved { executed_at, .. } => *executed_at,
            Self::Pending | Self::Rejected { .. } => None,
        }
    }
}
