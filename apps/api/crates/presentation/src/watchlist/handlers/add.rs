use axum::{Extension, Json, extract::State, http::StatusCode};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::extract::ApiJson;
use crate::problem::{
    AlreadySavedResponse, ApiError, ForbiddenResponse, InvalidWatchlistResponse,
    ServiceErrorResponses, UnauthorizedResponse, UnsupportedMediaTypeResponse,
};
use crate::state::AppState;
use crate::watchlist::dto::{AddWatchlistRequest, WatchlistEnvelope, WatchlistResponse};
use crate::watchlist::examples;

#[utoipa::path(
    post,
    path = "/watchlist",
    operation_id = "addWatchlistItem",
    tag = "watchlist",
    summary = "Simpan area ke daftar incaran",
    description = "Menyimpan satu area untuk satu jenis usaha atas nama pemilik. `areaId`: nomor kecamatan. `profile`: kopi atau makan. `note`: catatan pilihan, paling banyak 200 karakter. Area dan jenis usaha yang sama hanya bisa disimpan sekali (409).",
    security(("cookieAuth" = [])),
    request_body(content = AddWatchlistRequest, example = json!(examples::add_request())),
    responses(
        (status = 201, description = "Area tersimpan.", body = WatchlistEnvelope, example = json!(examples::created())),
        InvalidWatchlistResponse,
        AlreadySavedResponse,
        UnauthorizedResponse,
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn add_watchlist_item(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiJson(request): ApiJson<AddWatchlistRequest>,
) -> Result<(StatusCode, Json<WatchlistEnvelope>), ApiError> {
    let view = state.watchlist.add(&owner, request.into()).await?;
    Ok((
        StatusCode::CREATED,
        Json(WatchlistEnvelope {
            data: WatchlistResponse::from(&view),
        }),
    ))
}
