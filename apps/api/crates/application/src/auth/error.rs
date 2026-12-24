use std::time::Duration;

use pandu_domain::StorageError;
use pandu_domain::business::BusinessNameError;
use pandu_domain::user::{EmailError, PasswordError, PersonNameError};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InvalidInput {
    #[error(transparent)]
    Name(#[from] PersonNameError),
    #[error(transparent)]
    Email(#[from] EmailError),
    #[error(transparent)]
    Password(#[from] PasswordError),
    #[error(transparent)]
    BusinessName(#[from] BusinessNameError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum Conflict {
    #[error("email sudah terdaftar")]
    EmailTaken,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AuthError {
    #[error("{} isian tidak valid", .0.len())]
    InvalidInput(Vec<InvalidInput>),
    #[error("email atau kata sandi salah")]
    InvalidCredentials,
    #[error("belum masuk atau sesi sudah berakhir")]
    Unauthenticated,
    #[error("tautan atur ulang kata sandi tidak berlaku")]
    InvalidResetToken,
    #[error("tidak punya akses")]
    Forbidden,
    #[error(transparent)]
    Conflict(#[from] Conflict),
    #[error("terlalu banyak percobaan, coba lagi dalam {retry_after:?}")]
    RateLimited { retry_after: Duration },
    #[error(transparent)]
    Infrastructure(#[from] StorageError),
}

impl AuthError {
    #[must_use]
    pub fn invalid_input(error: impl Into<InvalidInput>) -> Self {
        Self::InvalidInput(vec![error.into()])
    }
}
