use axum::{Extension, Json, extract::State, http::StatusCode};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::extract::ApiJson;
use crate::problem::{
    ApiError, ForbiddenResponse, InvalidSaleResponse, ServiceErrorResponses, UnauthorizedResponse,
    UnsupportedMediaTypeResponse,
};
use crate::sales::dto::{CreateSaleRequest, SaleEnvelope, SaleResponse};
use crate::sales::examples;
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/sales",
    operation_id = "createSale",
    tag = "sales",
    summary = "Catat satu penjualan",
    description = "`date` tidak boleh di masa depan menurut tanggal Jakarta. `menuItemId` harus menu milik usaha ini. Penjualan yang sama persis boleh dicatat lagi dan akan muncul di daftar data ganda.",
    security(("cookieAuth" = [])),
    request_body(content = CreateSaleRequest, example = json!(examples::create_request())),
    responses(
        (status = 201, description = "Penjualan tersimpan.", body = SaleEnvelope, example = json!(examples::sale())),
        UnauthorizedResponse,
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        InvalidSaleResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn create_sale(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiJson(request): ApiJson<CreateSaleRequest>,
) -> Result<(StatusCode, Json<SaleEnvelope>), ApiError> {
    let record = state.sales.create(&owner, request.into()).await?;
    Ok((
        StatusCode::CREATED,
        Json(SaleEnvelope {
            data: SaleResponse::from(&record),
        }),
    ))
}
