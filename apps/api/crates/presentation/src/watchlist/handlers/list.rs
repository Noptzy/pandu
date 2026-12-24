use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::problem::{ApiError, ServiceErrorResponses, UnauthorizedResponse};
use crate::state::AppState;
use crate::watchlist::dto::{WatchlistListEnvelope, WatchlistResponse};
use crate::watchlist::examples;

#[utoipa::path(
    get,
    path = "/watchlist",
    operation_id = "listWatchlist",
    tag = "watchlist",
    summary = "Daftar incaran milik usaha",
    description = "Area yang disimpan usaha yang sedang masuk, paling baru dulu. Skor, peringkat, dan vonis dihitung server dari data area sesuai jenis usaha tiap item: kopi (kedai kopi) atau makan (warung makan). Daftar tidak berhalaman karena satu area hanya bisa disimpan sekali per jenis usaha.",
    security(("cookieAuth" = [])),
    responses(
        (status = 200, description = "Daftar incaran.", body = WatchlistListEnvelope, example = json!(examples::list())),
        UnauthorizedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn list_watchlist(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
) -> Result<Json<WatchlistListEnvelope>, ApiError> {
    let views = state.watchlist.list(&owner).await?;
    Ok(Json(WatchlistListEnvelope {
        data: views.iter().map(WatchlistResponse::from).collect(),
    }))
}
