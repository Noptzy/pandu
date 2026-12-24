use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::extract::ApiQuery;
use crate::problem::{
    ApiError, InvalidListQueryResponse, ServiceErrorResponses, UnauthorizedResponse,
};
use crate::sales::dto::{SaleListEnvelope, SaleListQuery};
use crate::sales::examples;
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/sales",
    operation_id = "listSales",
    tag = "sales",
    summary = "Daftar penjualan",
    description = "Penjualan milik usaha yang sedang masuk, terbaru dulu. `from` dan `to` menyaring tanggal penjualan (termasuk kedua ujungnya).",
    security(("cookieAuth" = [])),
    params(
        ("from" = Option<String>, Query, description = "Tanggal awal, YYYY-MM-DD.", example = "2026-12-01"),
        ("to" = Option<String>, Query, description = "Tanggal akhir, YYYY-MM-DD.", example = "2026-12-16"),
        ("page" = Option<u32>, Query, description = "Halaman, mulai dari 1.", example = 1),
        ("pageSize" = Option<u32>, Query, description = "10 (bawaan), 20, 50, atau 100.", example = 10)
    ),
    responses(
        (status = 200, description = "Daftar penjualan.", body = SaleListEnvelope, example = json!(examples::sale_list())),
        UnauthorizedResponse,
        InvalidListQueryResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn list_sales(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiQuery(query): ApiQuery<SaleListQuery>,
) -> Result<Json<SaleListEnvelope>, ApiError> {
    let page = state.sales.list(&owner, query.into()).await?;
    Ok(Json(SaleListEnvelope::from(&page)))
}
