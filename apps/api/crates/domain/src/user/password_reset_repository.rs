use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::StorageError;
use crate::user::{PasswordHash, ResetToken};

pub trait PasswordResetRepository: Send + Sync {
    fn issue(
        &self,
        user_id: Uuid,
        token: &ResetToken,
        issued_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn find_pending(
        &self,
        token: &ResetToken,
        now: DateTime<Utc>,
    ) -> impl Future<Output = Result<Option<Uuid>, StorageError>> + Send;

    fn redeem(
        &self,
        token: &ResetToken,
        password_hash: &PasswordHash,
        notice_id: Uuid,
        now: DateTime<Utc>,
    ) -> impl Future<Output = Result<Option<Uuid>, StorageError>> + Send;
}
