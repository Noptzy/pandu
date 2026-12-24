use thiserror::Error;
use uuid::Uuid;

use crate::StorageError;
use crate::business::Business;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BusinessWriteError {
    #[error("kecamatan tidak ditemukan")]
    UnknownArea,
    #[error("usaha tidak ditemukan")]
    Missing,
    #[error(transparent)]
    Storage(#[from] StorageError),
}

pub trait BusinessRepository: Send + Sync {
    fn find_by_owner(
        &self,
        owner_id: Uuid,
    ) -> impl Future<Output = Result<Option<Business>, StorageError>> + Send;

    fn update(
        &self,
        business: &Business,
    ) -> impl Future<Output = Result<(), BusinessWriteError>> + Send;

    fn delete_with_account(
        &self,
        business: &Business,
    ) -> impl Future<Output = Result<(), BusinessWriteError>> + Send;
}
