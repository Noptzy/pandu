use thiserror::Error;
use uuid::Uuid;

use crate::StorageError;
use crate::menu::MenuItem;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MenuWriteError {
    #[error("nama menu sudah dipakai")]
    NameTaken,
    #[error("menu tidak ditemukan")]
    Missing,
    #[error(transparent)]
    Storage(#[from] StorageError),
}

pub trait MenuRepository: Send + Sync {
    fn list(
        &self,
        business_id: Uuid,
    ) -> impl Future<Output = Result<Vec<MenuItem>, StorageError>> + Send;

    fn find(
        &self,
        business_id: Uuid,
        id: Uuid,
    ) -> impl Future<Output = Result<Option<MenuItem>, StorageError>> + Send;

    fn insert(&self, item: &MenuItem) -> impl Future<Output = Result<(), MenuWriteError>> + Send;

    fn update(&self, item: &MenuItem) -> impl Future<Output = Result<(), MenuWriteError>> + Send;

    fn delete(
        &self,
        business_id: Uuid,
        id: Uuid,
    ) -> impl Future<Output = Result<bool, StorageError>> + Send;
}
