use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::problem::{ApiError, ServiceErrorResponses, UnauthorizedResponse};
use crate::production::dto::{PriorityEnvelope, PriorityResponse};
use crate::production::examples;
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/production/priority",
    operation_id = "getProductionPriority",
    tag = "production",
    summary = "Prioritas dan jumlah produksi besok",
    description = "Dihitung dengan SAW dari penjualan 30 hari terakhir menurut tanggal Jakarta; `planDate` adalah besok. Menu tanpa penjualan di rentang itu ada di urutan bawah dengan skor 0 dan catatan.",
    security(("cookieAuth" = [])),
    responses(
        (status = 200, description = "Peringkat dan jumlah produksi.", body = PriorityEnvelope, example = json!(examples::priority())),
        UnauthorizedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn get_production_priority(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
) -> Result<Json<PriorityEnvelope>, ApiError> {
    let report = state.production.priority(&owner).await?;
    Ok(Json(PriorityEnvelope {
        data: PriorityResponse::from(&report),
    }))
}
