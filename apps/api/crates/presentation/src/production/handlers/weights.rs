use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::problem::{ApiError, ServiceErrorResponses, UnauthorizedResponse};
use crate::production::dto::{WeightsEnvelope, WeightsResponse};
use crate::production::examples;
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/production/weights",
    operation_id = "getProductionWeights",
    tag = "production",
    summary = "Bobot prioritas produksi",
    description = "Bobot enam kriteria yang dipakai menghitung prioritas. Sebelum diubah, bawaannya terlaris.",
    security(("cookieAuth" = [])),
    responses(
        (status = 200, description = "Bobot yang berlaku.", body = WeightsEnvelope, example = json!(examples::weights())),
        UnauthorizedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn get_production_weights(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
) -> Result<Json<WeightsEnvelope>, ApiError> {
    let setting = state.production.weights(&owner).await?;
    Ok(Json(WeightsEnvelope {
        data: WeightsResponse::from(&setting),
    }))
}
