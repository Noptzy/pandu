use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use serde::Deserialize;
use tracing::instrument;

use crate::approval::dto::{ApprovalListEnvelope, ApprovalResponse};
use crate::approval::examples;
use crate::extract::ApiQuery;
use crate::problem::{
    ApiError, InvalidStatusResponse, ServiceErrorResponses, UnauthorizedResponse,
};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct StatusQuery {
    status: Option<String>,
}

#[utoipa::path(
    get,
    path = "/approvals",
    operation_id = "listApprovals",
    tag = "approvals",
    summary = "Persetujuan milik usaha",
    description = "Daftar permintaan persetujuan milik usaha yang sedang masuk, paling baru dulu, paling banyak 50. `status=pending` berisi yang menunggu (urut waktu diminta), `status=decided` berisi yang sudah disetujui atau ditolak (urut waktu diputuskan), tanpa `status` berisi semuanya. Judul, keterangan, dan rincian disusun server dalam bahasa Indonesia biasa.",
    security(("cookieAuth" = [])),
    params(
        ("status" = Option<String>, Query, description = "pending atau decided. Kosong berarti semua.", example = "pending")
    ),
    responses(
        (status = 200, description = "Daftar persetujuan.", body = ApprovalListEnvelope, example = json!(examples::list())),
        InvalidStatusResponse,
        UnauthorizedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn list_approvals(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiQuery(query): ApiQuery<StatusQuery>,
) -> Result<Json<ApprovalListEnvelope>, ApiError> {
    let views = state
        .approvals
        .list(&owner, query.status.as_deref())
        .await?;
    Ok(Json(ApprovalListEnvelope {
        data: views.iter().map(ApprovalResponse::from).collect(),
    }))
}
