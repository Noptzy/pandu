use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::extract::ApiJson;
use crate::problem::{
    ApiError, ForbiddenResponse, ImportTokenResponse, MenuChangedResponse, ServiceErrorResponses,
    UnauthorizedResponse, UnsupportedMediaTypeResponse,
};
use crate::sales::dto::{ImportCommitRequest, ImportedEnvelope, ImportedResponse};
use crate::sales::examples;
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/sales/import",
    operation_id = "importSales",
    tag = "sales",
    summary = "Simpan baris yang lolos pratinjau",
    description = "Hanya baris berstatus valid yang disimpan. Baris yang sejak pratinjau sudah tersimpan dilewati. Token hanya bisa dipakai sekali.",
    security(("cookieAuth" = [])),
    request_body(content = ImportCommitRequest, example = json!(examples::commit_request())),
    responses(
        (status = 200, description = "Jumlah baris yang disimpan.", body = ImportedEnvelope, example = json!(examples::imported())),
        UnauthorizedResponse,
        ForbiddenResponse,
        MenuChangedResponse,
        UnsupportedMediaTypeResponse,
        ImportTokenResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn import_sales(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiJson(request): ApiJson<ImportCommitRequest>,
) -> Result<Json<ImportedEnvelope>, ApiError> {
    let imported = state.sales.commit(&owner, request.token).await?;
    Ok(Json(ImportedEnvelope {
        data: ImportedResponse { imported },
    }))
}
