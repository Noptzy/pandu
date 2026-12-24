use std::sync::Arc;

use pandu_domain::StorageError;
use pandu_domain::approval::{ActionKind, ActionSummary, Actor, ApprovalAction};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ActionFailure {
    #[error("tindakan {} belum bisa dijalankan", .0.as_str())]
    Unavailable(ActionKind),
    #[error("area {0} tidak ditemukan")]
    UnknownArea(u32),
    #[error("semua menu di rencana ini sudah tidak ada")]
    MenuGone,
    #[error(transparent)]
    Storage(#[from] StorageError),
}

pub trait ActionExecutor<U: Send>: Send + Sync {
    fn describe(
        &self,
        business_id: Uuid,
        action: &ApprovalAction,
    ) -> impl Future<Output = Result<ActionSummary, ActionFailure>> + Send;

    fn execute(
        &self,
        unit: &mut U,
        actor: Actor,
        action: &ApprovalAction,
    ) -> impl Future<Output = Result<(), ActionFailure>> + Send;
}

impl<U: Send, E: ActionExecutor<U>> ActionExecutor<U> for Arc<E> {
    fn describe(
        &self,
        business_id: Uuid,
        action: &ApprovalAction,
    ) -> impl Future<Output = Result<ActionSummary, ActionFailure>> + Send {
        self.as_ref().describe(business_id, action)
    }

    fn execute(
        &self,
        unit: &mut U,
        actor: Actor,
        action: &ApprovalAction,
    ) -> impl Future<Output = Result<(), ActionFailure>> + Send {
        self.as_ref().execute(unit, actor, action)
    }
}
