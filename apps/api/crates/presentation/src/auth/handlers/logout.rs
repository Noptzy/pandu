use axum::{
    extract::State,
    http::{HeaderMap, StatusCode, header::SET_COOKIE},
    response::{IntoResponse, Response},
};
use tracing::instrument;

use crate::auth::cookie::{cleared_cookie, read_session_tokens};
use crate::problem::{
    ApiError, ForbiddenResponse, ServiceErrorResponses, UnsupportedMediaTypeResponse,
};
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/auth/logout",
    operation_id = "logoutAccount",
    tag = "auth",
    summary = "Keluar",
    description = "Mencabut sesi yang dikirim lewat cookie dan menghapus cookie di browser. Aman dipanggil berulang atau tanpa sesi: hasilnya tetap 204. Tetap membutuhkan `Origin` dan `Content-Type: application/json`.",
    responses(
        (
            status = 204,
            description = "Sesi dicabut dan cookie dihapus.",
            headers(("Set-Cookie" = String, description = "pandu_session=; Max-Age=0"))
        ),
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all)]
pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    for token in read_session_tokens(&headers) {
        state.auth.logout(Some(&token)).await?;
    }
    Ok((
        StatusCode::NO_CONTENT,
        [(SET_COOKIE, cleared_cookie(state.cookie_secure))],
    )
        .into_response())
}
