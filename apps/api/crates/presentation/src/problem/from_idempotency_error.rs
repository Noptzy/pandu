use pandu_application::idempotency::IdempotencyError;

use super::api_error::ApiError;
use super::details::FieldIssue;
use super::from_auth_error::storage_failure;
use crate::middleware::IDEMPOTENCY_KEY_LOCATION;

fn conflict(code: &str, detail: &str) -> ApiError {
    ApiError::Conflict(FieldIssue::new(IDEMPOTENCY_KEY_LOCATION, code, detail))
}

impl From<IdempotencyError> for ApiError {
    fn from(error: IdempotencyError) -> Self {
        match error {
            IdempotencyError::StillRunning => conflict(
                "REQUEST_STILL_RUNNING",
                "Permintaan yang sama masih diproses. Tunggu sebentar lalu coba lagi.",
            ),
            IdempotencyError::KeyReused => conflict(
                "IDEMPOTENCY_KEY_REUSED",
                "Kunci permintaan ini sudah dipakai untuk isian lain. Muat ulang halaman lalu coba lagi.",
            ),
            IdempotencyError::Infrastructure(storage) => storage_failure(storage),
        }
    }
}
