use thiserror::Error;
use uuid::Uuid;

use crate::StorageError;
use crate::user::Account;
use crate::user::Email;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RegisterError {
    #[error("email sudah terdaftar")]
    EmailTaken,
    #[error(transparent)]
    Storage(#[from] StorageError),
}

pub trait UserRepository: Send + Sync {
    fn register(&self, account: &Account)
    -> impl Future<Output = Result<(), RegisterError>> + Send;

    fn remove(&self, user_id: Uuid) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn find_by_email(
        &self,
        email: &Email,
    ) -> impl Future<Output = Result<Option<Account>, StorageError>> + Send;

    fn find_by_id(
        &self,
        user_id: Uuid,
    ) -> impl Future<Output = Result<Option<Account>, StorageError>> + Send;
}
