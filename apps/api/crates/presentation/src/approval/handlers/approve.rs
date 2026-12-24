use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;
use uuid::Uuid;

use crate::approval::dto::{ApprovalEnvelope, ApprovalResponse};
use crate::approval::examples;
use crate::extract::ApiPath;
use crate::problem::{
    APPROVAL_NOT_FOUND, ApiError, ApprovalConflictResponse, ApprovalNotFoundResponse,
    ForbiddenResponse, ServiceErrorResponses, UnauthorizedResponse, UnsupportedMediaTypeResponse,
};
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/approvals/{id}/approve",
    operation_id = "approveApproval",
    tag = "approvals",
    summary = "Setujui permintaan lalu jalankan aksinya",
    description = "Menjalankan aksi permintaan tepat satu kali dan menandainya disetujui dalam satu transaksi. Bila aksinya gagal, permintaan tetap menunggu dan bisa disetujui lagi. Permintaan yang sudah diputuskan dijawab 409. Tidak ada isi permintaan, tetapi Content-Type application/json tetap wajib.",
    security(("cookieAuth" = [])),
    params(("id" = Uuid, Path, description = "Nomor permintaan.", example = "3f1c7a52-9d1e-4b86-a0c4-5e2f8b71d9a3")),
    responses(
        (status = 200, description = "Permintaan disetujui dan aksinya sudah dijalankan.", body = ApprovalEnvelope, example = json!(examples::approved())),
        ApprovalNotFoundResponse,
        ApprovalConflictResponse,
        UnauthorizedResponse,
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn approve_approval(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiPath(raw_id): ApiPath<String>,
) -> Result<Json<ApprovalEnvelope>, ApiError> {
    let id = Uuid::parse_str(&raw_id).map_err(|_| ApiError::Missing(APPROVAL_NOT_FOUND))?;
    let view = state.approvals.approve(&owner, id).await?;
    Ok(Json(ApprovalEnvelope {
        data: ApprovalResponse::from(&view),
    }))
}
