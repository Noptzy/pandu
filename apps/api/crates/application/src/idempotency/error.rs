use pandu_domain::StorageError;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IdempotencyError {
    #[error("the same request is still being processed")]
    StillRunning,
    #[error("the key already belongs to a different request")]
    KeyReused,
    #[error(transparent)]
    Infrastructure(#[from] StorageError),
}
