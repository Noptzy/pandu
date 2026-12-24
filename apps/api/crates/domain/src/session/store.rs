use std::time::Duration;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::StorageError;
use crate::session::{Session, SessionToken};

pub trait SessionStore: Send + Sync {
    fn create(
        &self,
        token: &SessionToken,
        session: &Session,
        time_to_live: Duration,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn find(
        &self,
        token: &SessionToken,
    ) -> impl Future<Output = Result<Option<Session>, StorageError>> + Send;

    fn touch(
        &self,
        token: &SessionToken,
        active_at: DateTime<Utc>,
        time_to_live: Duration,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn revoke(&self, token: &SessionToken)
    -> impl Future<Output = Result<(), StorageError>> + Send;

    fn revoke_all(&self, user_id: Uuid) -> impl Future<Output = Result<(), StorageError>> + Send;
}
