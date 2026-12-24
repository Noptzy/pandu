use axum::{Extension, extract::State, http::StatusCode};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;
use uuid::Uuid;

use crate::extract::ApiPath;
use crate::problem::{
    ApiError, ForbiddenResponse, InvalidInputResponse, MenuItemNotFoundResponse,
    ServiceErrorResponses, UnauthorizedResponse, UnsupportedMediaTypeResponse,
};
use crate::state::AppState;

#[utoipa::path(
    delete,
    path = "/menu/{id}",
    operation_id = "deleteMenuItem",
    tag = "menu",
    summary = "Hapus menu beserta penjualannya",
    description = "Menu dan semua baris penjualannya dihapus dan tidak bisa dikembalikan. `salesCount` pada daftar menu dipakai untuk memperingatkan pemilik sebelum menghapus.",
    security(("cookieAuth" = [])),
    params(("id" = Uuid, Path, description = "Nomor menu.")),
    responses(
        (status = 204, description = "Menu dan penjualannya dihapus."),
        UnauthorizedResponse,
        ForbiddenResponse,
        MenuItemNotFoundResponse,
        UnsupportedMediaTypeResponse,
        InvalidInputResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id, target_id = %id))]
pub async fn delete_menu_item(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.menu.delete(&owner, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
