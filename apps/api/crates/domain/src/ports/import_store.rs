use std::time::Duration;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::StorageError;
use crate::sales::SaleFacts;

pub const PREVIEW_TTL: Duration = Duration::from_mins(15);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingImport {
    pub rows: Vec<SaleFacts>,
    pub expires_at: DateTime<Utc>,
}

pub trait ImportStore: Send + Sync {
    fn put(
        &self,
        business_id: Uuid,
        pending: &PendingImport,
        time_to_live: Duration,
    ) -> impl Future<Output = Result<String, StorageError>> + Send;

    fn take(
        &self,
        business_id: Uuid,
        token: &str,
    ) -> impl Future<Output = Result<Option<PendingImport>, StorageError>> + Send;

    fn restore(
        &self,
        business_id: Uuid,
        token: &str,
        pending: &PendingImport,
        time_to_live: Duration,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;
}
