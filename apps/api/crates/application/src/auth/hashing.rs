use pandu_domain::StorageError;
use pandu_domain::ports::{HashError, PasswordHasher};
use pandu_domain::user::{Password, PasswordHash};

use super::error::AuthError;
use super::limits::HASHING_BUSY_RETRY;

const HASHING_FAILED: &str = "pengaman kata sandi gagal";

fn failure(error: HashError) -> AuthError {
    match error {
        HashError::Saturated => AuthError::RateLimited {
            retry_after: HASHING_BUSY_RETRY,
        },
        HashError::Failed => StorageError::Corrupt(HASHING_FAILED.to_owned()).into(),
    }
}

pub async fn hash_password(
    hasher: &impl PasswordHasher,
    password: &Password,
) -> Result<PasswordHash, AuthError> {
    hasher.hash(password).await.map_err(failure)
}

pub async fn verify_password(
    hasher: &impl PasswordHasher,
    password: &Password,
    stored: Option<&PasswordHash>,
) -> Result<bool, AuthError> {
    hasher
        .verify_or_decoy(password, stored)
        .await
        .map_err(failure)
}
