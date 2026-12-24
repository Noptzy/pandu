use axum::{Extension, Json, extract::State, http::StatusCode};
use pandu_application::auth::AuthenticatedOwner;
use pandu_application::production::draft_plan;
use tracing::instrument;

use crate::approval::dto::{ApprovalEnvelope, ApprovalResponse};
use crate::problem::{
    ApiError, ForbiddenResponse, PlanRequestRejectedResponse, ServiceErrorResponses,
    UnauthorizedResponse, UnsupportedMediaTypeResponse,
};
use crate::production::examples;
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/production/plan",
    operation_id = "requestProductionPlan",
    tag = "production",
    summary = "Minta persetujuan rencana produksi besok",
    description = "Menghitung prioritas saat ini lalu membuat permintaan persetujuan berisi menu yang jumlahnya lebih dari nol, bertanggal `planDate` saat permintaan dibuat. Belum ada yang disimpan sampai disetujui lewat /approvals/{id}/approve. Tidak ada isi permintaan, tetapi Content-Type application/json tetap wajib.",
    security(("cookieAuth" = [])),
    responses(
        (status = 201, description = "Permintaan dibuat dan menunggu persetujuan.", body = ApprovalEnvelope, example = json!(examples::plan_request())),
        UnauthorizedResponse,
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        PlanRequestRejectedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn request_production_plan(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
) -> Result<(StatusCode, Json<ApprovalEnvelope>), ApiError> {
    let report = state.production.priority(&owner).await?;
    let view = state
        .approvals
        .request(&owner, draft_plan(&report)?)
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApprovalEnvelope {
            data: ApprovalResponse::from(&view),
        }),
    ))
}
