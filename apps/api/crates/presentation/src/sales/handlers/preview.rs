use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::extract::ApiJson;
use crate::problem::{
    ApiError, ForbiddenResponse, ImportRejectedResponse, PayloadTooLargeResponse,
    ServiceErrorResponses, UnauthorizedResponse, UnsupportedMediaTypeResponse,
};
use crate::sales::dto::{ImportPreviewEnvelope, ImportPreviewRequest, ImportPreviewResponse};
use crate::sales::examples;
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/sales/import/preview",
    operation_id = "previewSalesImport",
    tag = "sales",
    summary = "Periksa file penjualan sebelum disimpan",
    description = "File CSV atau Excel (.xlsx) dikirim sebagai base64, maksimal 2 MB dan 5.000 baris. Baris pertama berisi kolom tanggal, produk (atau menu), jumlah, dan pendapatan. Tidak ada yang disimpan: setiap baris diberi status valid, invalid, atau duplicate. `token` berlaku 15 menit, sekali pakai, dan hanya untuk usaha ini; pratinjau baru menggantikan yang lama.",
    security(("cookieAuth" = [])),
    request_body(content = ImportPreviewRequest, example = json!(examples::preview_request())),
    responses(
        (status = 200, description = "Hasil pemeriksaan.", body = ImportPreviewEnvelope, example = json!(examples::preview())),
        UnauthorizedResponse,
        ForbiddenResponse,
        PayloadTooLargeResponse,
        UnsupportedMediaTypeResponse,
        ImportRejectedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn preview_sales_import(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiJson(request): ApiJson<ImportPreviewRequest>,
) -> Result<Json<ImportPreviewEnvelope>, ApiError> {
    let preview = state
        .sales
        .preview(&owner, request.file_name, request.content_base64)
        .await?;
    Ok(Json(ImportPreviewEnvelope {
        data: ImportPreviewResponse::from(&preview),
    }))
}
