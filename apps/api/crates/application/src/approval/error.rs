use pandu_domain::StorageError;
use pandu_domain::approval::{ActionError, ApprovalStatus, TransitionError, UnknownStatusFilter};
use thiserror::Error;

use super::action_executor::ActionFailure;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ApprovalError {
    #[error("permintaan tidak ditemukan")]
    NotFound,
    #[error("permintaan sudah {0} dan tidak bisa diputuskan lagi")]
    AlreadyDecided(ApprovalStatus),
    #[error("status {0:?} tidak dikenal")]
    UnknownStatusFilter(String),
    #[error(transparent)]
    InvalidAction(#[from] ActionError),
    #[error(transparent)]
    Action(ActionFailure),
    #[error(transparent)]
    Infrastructure(#[from] StorageError),
}

impl From<ActionFailure> for ApprovalError {
    fn from(failure: ActionFailure) -> Self {
        match failure {
            ActionFailure::Storage(storage) => Self::Infrastructure(storage),
            other => Self::Action(other),
        }
    }
}

impl From<UnknownStatusFilter> for ApprovalError {
    fn from(UnknownStatusFilter(raw): UnknownStatusFilter) -> Self {
        Self::UnknownStatusFilter(raw)
    }
}

impl From<TransitionError> for ApprovalError {
    fn from(error: TransitionError) -> Self {
        match error {
            TransitionError::ForeignBusiness => Self::NotFound,
            TransitionError::NotPending(status) | TransitionError::NotApproved(status) => {
                Self::AlreadyDecided(status)
            }
            TransitionError::AlreadyExecuted => Self::AlreadyDecided(ApprovalStatus::Approved),
        }
    }
}
