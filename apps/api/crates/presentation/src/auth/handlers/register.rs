use axum::{extract::State, http::StatusCode, response::Response};
use pandu_application::auth::RegisterCommand;
use tracing::instrument;

use crate::auth::dto::{CurrentUserEnvelope, RegisterRequest};
use crate::auth::examples;
use crate::auth::signed_in_response::signed_in_response;
use crate::extract::{ApiJson, ClientIp};
use crate::problem::{
    ApiError, ConflictResponse, ForbiddenResponse, InvalidBodyResponse, RateLimitedResponse,
    ServiceErrorResponses, UnsupportedMediaTypeResponse,
};
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/auth/register",
    operation_id = "registerAccount",
    tag = "auth",
    summary = "Daftar akun baru",
    description = "Membuat akun dan usaha pertama dalam satu langkah, lalu langsung masuk lewat cookie `pandu_session`. Kata sandi 12 sampai 128 karakter, nama usaha minimal 2 huruf. Permintaan harus memakai `Content-Type: application/json` dan header `Origin` sama dengan alamat aplikasi.",
    request_body(content = RegisterRequest, example = json!(examples::register_request())),
    responses(
        (
            status = 201,
            description = "Akun dan usaha dibuat. Cookie sesi dikirim lewat Set-Cookie (HttpOnly, SameSite=Lax).",
            body = CurrentUserEnvelope,
            headers(("Set-Cookie" = String, description = "pandu_session=<token>; HttpOnly; SameSite=Lax; Path=/")),
            example = json!(examples::current_user())
        ),
        InvalidBodyResponse,
        ConflictResponse,
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        RateLimitedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all)]
pub async fn register(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    ApiJson(request): ApiJson<RegisterRequest>,
) -> Result<Response, ApiError> {
    let signed_in = state
        .auth
        .register(RegisterCommand {
            name: request.name,
            email: request.email,
            password: request.password,
            business_name: request.business_name,
            client_ip,
        })
        .await?;
    Ok(signed_in_response(
        StatusCode::CREATED,
        &signed_in,
        state.cookie_secure,
    ))
}
