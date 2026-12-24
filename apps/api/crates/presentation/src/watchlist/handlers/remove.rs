use axum::{Extension, extract::State, http::StatusCode};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;
use uuid::Uuid;

use crate::extract::ApiPath;
use crate::problem::{
    ApiError, ForbiddenResponse, ServiceErrorResponses, UnauthorizedResponse,
    UnsupportedMediaTypeResponse, WATCHLIST_NOT_FOUND, WatchlistNotFoundResponse,
};
use crate::state::AppState;

#[utoipa::path(
    delete,
    path = "/watchlist/{id}",
    operation_id = "removeWatchlistItem",
    tag = "watchlist",
    summary = "Hapus area dari daftar incaran",
    description = "Menghapus satu item milik usaha yang sedang masuk. Item milik usaha lain dijawab 404. Content-Type application/json tetap wajib.",
    security(("cookieAuth" = [])),
    params(("id" = Uuid, Path, description = "Nomor item incaran.", example = "8a4d2c61-7b0f-4e39-95a8-1c6f3d20e7b4")),
    responses(
        (status = 204, description = "Item dihapus."),
        WatchlistNotFoundResponse,
        UnauthorizedResponse,
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn remove_watchlist_item(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiPath(raw_id): ApiPath<String>,
) -> Result<StatusCode, ApiError> {
    let id = Uuid::parse_str(&raw_id).map_err(|_| ApiError::Missing(WATCHLIST_NOT_FOUND))?;
    state.watchlist.remove(&owner, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
