use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::problem::{ApiError, ServiceErrorResponses, UnauthorizedResponse};
use crate::production::dto::{PlanEnvelope, PlanResponse};
use crate::production::examples;
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/production/plan",
    operation_id = "getProductionPlan",
    tag = "production",
    summary = "Rencana produksi terakhir yang disetujui",
    description = "`data` bernilai null bila belum ada rencana yang disetujui pemilik.",
    security(("cookieAuth" = [])),
    responses(
        (status = 200, description = "Rencana terakhir, atau null.", body = PlanEnvelope, example = json!(examples::plan())),
        UnauthorizedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn get_production_plan(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
) -> Result<Json<PlanEnvelope>, ApiError> {
    let plan = state.production.plan(&owner).await?;
    Ok(Json(PlanEnvelope {
        data: plan.as_ref().map(PlanResponse::from),
    }))
}
