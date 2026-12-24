use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::extract::ApiQuery;
use crate::menu::dto::{MenuListEnvelope, MenuListQuery};
use crate::menu::examples;
use crate::problem::{
    ApiError, InvalidListQueryResponse, ServiceErrorResponses, UnauthorizedResponse,
};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/menu",
    operation_id = "listMenu",
    tag = "menu",
    summary = "Daftar menu usaha",
    description = "Menu milik usaha yang sedang masuk, beserta jumlah baris penjualan dan rata-rata terjual per hari selama 30 hari terakhir.",
    security(("cookieAuth" = [])),
    params(
        ("search" = Option<String>, Query, description = "Cari nama menu, maksimal 100 karakter.", example = "kopi"),
        ("category" = Option<String>, Query, description = "minuman, makanan, camilan, atau lainnya.", example = "minuman"),
        ("sort" = Option<String>, Query, description = "createdAt (bawaan), name, margin, atau dailySales.", example = "margin"),
        ("order" = Option<String>, Query, description = "asc atau desc (bawaan).", example = "desc"),
        ("page" = Option<u32>, Query, description = "Halaman, mulai dari 1.", example = 1),
        ("pageSize" = Option<u32>, Query, description = "10 (bawaan), 20, 50, atau 100.", example = 10)
    ),
    responses(
        (status = 200, description = "Daftar menu.", body = MenuListEnvelope, example = json!(examples::menu_list())),
        UnauthorizedResponse,
        InvalidListQueryResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn list_menu(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiQuery(query): ApiQuery<MenuListQuery>,
) -> Result<Json<MenuListEnvelope>, ApiError> {
    let page = state.menu.list(&owner, query.into()).await?;
    Ok(Json(MenuListEnvelope::from(&page)))
}
