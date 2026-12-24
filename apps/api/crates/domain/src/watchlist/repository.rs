use uuid::Uuid;

use crate::StorageError;
use crate::watchlist::WatchlistItem;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchlistEntry {
    pub item: WatchlistItem,
    pub saved_by_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Insertion {
    Saved { saved_by_name: String },
    Duplicate,
}

pub trait WatchlistRepository: Send + Sync {
    fn list(
        &self,
        business_id: Uuid,
    ) -> impl Future<Output = Result<Vec<WatchlistEntry>, StorageError>> + Send;

    fn insert(
        &self,
        item: &WatchlistItem,
    ) -> impl Future<Output = Result<Insertion, StorageError>> + Send;

    fn delete(
        &self,
        business_id: Uuid,
        id: Uuid,
    ) -> impl Future<Output = Result<bool, StorageError>> + Send;
}

pub trait WatchlistWriter<U: Send>: Send + Sync {
    fn insert_within(
        &self,
        unit: &mut U,
        item: &WatchlistItem,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;
}
