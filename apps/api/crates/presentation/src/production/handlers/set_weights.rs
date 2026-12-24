use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::extract::ApiJson;
use crate::problem::{
    ApiError, ForbiddenResponse, InvalidWeightsResponse, ServiceErrorResponses,
    UnauthorizedResponse, UnsupportedMediaTypeResponse,
};
use crate::production::dto::{SetWeightsRequest, WeightsEnvelope, WeightsResponse};
use crate::production::examples;
use crate::state::AppState;

#[utoipa::path(
    put,
    path = "/production/weights",
    operation_id = "setProductionWeights",
    tag = "production",
    summary = "Simpan bobot prioritas",
    description = "Kirim `preset` (terlaris, untung, atau modal) atau `weights` berisi keenam kriteria dengan total tepat 100. Bobot sendiri tersimpan sebagai custom.",
    security(("cookieAuth" = [])),
    request_body(content = SetWeightsRequest, example = json!(examples::set_weights_request())),
    responses(
        (status = 200, description = "Bobot tersimpan.", body = WeightsEnvelope, example = json!(examples::weights())),
        UnauthorizedResponse,
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        InvalidWeightsResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn set_production_weights(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiJson(request): ApiJson<SetWeightsRequest>,
) -> Result<Json<WeightsEnvelope>, ApiError> {
    let setting = state.production.set_weights(&owner, request.into()).await?;
    Ok(Json(WeightsEnvelope {
        data: WeightsResponse::from(&setting),
    }))
}
