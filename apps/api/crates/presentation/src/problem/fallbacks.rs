use std::any::Any;

use axum::response::{IntoResponse, Response};
use tower::BoxError;

use super::api_error::ApiError;

pub async fn route_not_found() -> ApiError {
    ApiError::RouteNotFound
}

pub async fn method_not_allowed() -> ApiError {
    ApiError::MethodNotAllowed
}

pub async fn timed_out(_error: BoxError) -> ApiError {
    tracing::warn!("permintaan melewati batas waktu");
    ApiError::TimedOut
}

#[must_use]
pub fn panicked(payload: &(dyn Any + Send)) -> Response {
    let reason = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("penyebab tidak diketahui");
    tracing::error!(%reason, "handler berhenti karena panic");
    ApiError::Internal.into_response()
}
