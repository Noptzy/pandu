use axum::Json;
use tracing::instrument;

use super::dto::{HealthResponse, HealthStatus};

#[utoipa::path(
    get,
    path = "/health",
    operation_id = "getHealth",
    tag = "health",
    responses((status = 200, description = "Layanan berjalan", body = HealthResponse))
)]
#[instrument(skip_all)]
pub async fn check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: HealthStatus::Ok,
    })
}
