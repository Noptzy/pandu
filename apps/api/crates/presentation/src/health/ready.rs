use std::time::Duration;

use axum::{Json, extract::State};
use tokio::time::timeout;
use tracing::instrument;

use super::dto::{ReadinessResponse, ReadinessStatus};
use crate::problem::{ApiError, ServiceErrorResponses};
use crate::state::AppState;

pub const READINESS_TIMEOUT: Duration = Duration::from_secs(2);

#[utoipa::path(
    get,
    path = "/readyz",
    operation_id = "getReadiness",
    tag = "health",
    summary = "Siap melayani",
    description = "Berhasil hanya bila penyimpanan data dan cache menjawab dalam dua detik. Dipakai untuk memeriksa rilis baru.",
    responses(
        (status = 200, description = "Semua ketergantungan menjawab.", body = ReadinessResponse),
        ServiceErrorResponses
    )
)]
#[instrument(skip_all)]
pub async fn ready(State(state): State<AppState>) -> Result<Json<ReadinessResponse>, ApiError> {
    match timeout(READINESS_TIMEOUT, state.readiness.ready()).await {
        Ok(Ok(())) => Ok(Json(ReadinessResponse {
            status: ReadinessStatus::Ready,
        })),
        Ok(Err(error)) => {
            tracing::warn!(%error, "dependencies are not ready");
            Err(ApiError::Unavailable)
        }
        Err(_) => {
            tracing::warn!("readiness check timed out");
            Err(ApiError::Unavailable)
        }
    }
}
