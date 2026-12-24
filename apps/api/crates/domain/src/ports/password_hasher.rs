use thiserror::Error;

use crate::user::{Password, PasswordHash};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum HashError {
    #[error("semua slot pengaman kata sandi sedang dipakai")]
    Saturated,
    #[error("pengaman kata sandi gagal")]
    Failed,
}

pub trait PasswordHasher: Send + Sync {
    fn hash(
        &self,
        password: &Password,
    ) -> impl Future<Output = Result<PasswordHash, HashError>> + Send;

    fn verify_or_decoy(
        &self,
        password: &Password,
        stored: Option<&PasswordHash>,
    ) -> impl Future<Output = Result<bool, HashError>> + Send;
}
