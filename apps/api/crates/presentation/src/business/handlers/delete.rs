use axum::{
    Extension,
    extract::State,
    http::{StatusCode, header::SET_COOKIE},
    response::{IntoResponse, Response},
};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::auth::cookie::cleared_cookie;
use crate::business::dto::DeleteBusinessRequest;
use crate::business::examples;
use crate::extract::ApiJson;
use crate::problem::{
    ApiError, BusinessNotFoundResponse, ConfirmMismatchResponse, ForbiddenResponse,
    ServiceErrorResponses, UnauthorizedResponse, UnsupportedMediaTypeResponse,
};
use crate::state::AppState;

#[utoipa::path(
    delete,
    path = "/business",
    operation_id = "deleteBusiness",
    tag = "business",
    summary = "Hapus usaha beserta akun dan semua datanya",
    description = "Menghapus usaha milik pengguna yang sedang masuk, semua data yang dimilikinya, dan akunnya sendiri dalam satu transaksi. Satu akun hanya punya satu usaha, jadi akun ikut terhapus dan tidak bisa dipakai masuk lagi. Semua sesi dicabut dan cookie dihapus; web mengarahkan pengguna ke halaman masuk. Pemilik harus mengirim `confirmName`: nama usaha persis seperti tersimpan (spasi di awal dan akhir diabaikan, huruf besar kecil dibedakan). Tidak bisa dibatalkan.",
    security(("cookieAuth" = [])),
    request_body(content = DeleteBusinessRequest, example = json!(examples::delete_request())),
    responses(
        (
            status = 204,
            description = "Usaha, data, dan akun dihapus. Cookie sesi dihapus lewat Set-Cookie.",
            headers(("Set-Cookie" = String, description = "pandu_session=; Max-Age=0"))
        ),
        ConfirmMismatchResponse,
        UnauthorizedResponse,
        ForbiddenResponse,
        BusinessNotFoundResponse,
        UnsupportedMediaTypeResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn delete_business(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiJson(request): ApiJson<DeleteBusinessRequest>,
) -> Result<Response, ApiError> {
    state.business.delete(&owner, request.into()).await?;
    Ok((
        StatusCode::NO_CONTENT,
        [(SET_COOKIE, cleared_cookie(state.cookie_secure))],
    )
        .into_response())
}
