use thiserror::Error;

use pandu_domain::StorageError;
use pandu_domain::ports::EmailError;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DeliveryError {
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error(transparent)]
    Email(#[from] EmailError),
}
