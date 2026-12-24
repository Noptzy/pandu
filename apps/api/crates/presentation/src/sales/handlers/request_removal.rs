use axum::{Extension, Json, extract::State, http::StatusCode};
use pandu_application::auth::AuthenticatedOwner;
use pandu_application::sales::draft_removal;
use tracing::instrument;

use crate::approval::dto::{ApprovalEnvelope, ApprovalResponse};
use crate::problem::{
    ApiError, ForbiddenResponse, NoDuplicatesResponse, ServiceErrorResponses, UnauthorizedResponse,
    UnsupportedMediaTypeResponse,
};
use crate::sales::examples;
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/sales/duplicates/removal-request",
    operation_id = "requestDuplicateRemoval",
    tag = "sales",
    summary = "Minta persetujuan menghapus penjualan ganda",
    description = "Membuat permintaan persetujuan untuk semua salinan berlebih saat ini. Belum ada yang dihapus sampai disetujui lewat /approvals/{id}/approve; saat itu pun satu baris dari tiap penjualan tetap disimpan. Tidak ada isi permintaan, tetapi Content-Type application/json tetap wajib.",
    security(("cookieAuth" = [])),
    responses(
        (status = 201, description = "Permintaan dibuat dan menunggu persetujuan.", body = ApprovalEnvelope, example = json!(examples::removal_request())),
        UnauthorizedResponse,
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        NoDuplicatesResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn request_duplicate_removal(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
) -> Result<(StatusCode, Json<ApprovalEnvelope>), ApiError> {
    let action = draft_removal(state.sales.duplicate_ids(&owner).await?)?;
    let view = state.approvals.request(&owner, action).await?;
    Ok((
        StatusCode::CREATED,
        Json(ApprovalEnvelope {
            data: ApprovalResponse::from(&view),
        }),
    ))
}
