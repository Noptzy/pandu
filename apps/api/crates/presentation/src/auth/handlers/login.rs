use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use pandu_application::auth::LoginCommand;
use tracing::instrument;

use crate::auth::cookie::read_session_tokens;
use crate::auth::dto::{CurrentUserEnvelope, LoginRequest};
use crate::auth::examples;
use crate::auth::signed_in_response::signed_in_response;
use crate::extract::{ApiJson, ClientIp};
use crate::problem::{
    ApiError, ForbiddenResponse, InvalidBodyResponse, InvalidCredentialsResponse,
    RateLimitedResponse, ServiceErrorResponses, UnsupportedMediaTypeResponse,
};
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/auth/login",
    operation_id = "loginAccount",
    tag = "auth",
    summary = "Masuk dengan email dan kata sandi",
    description = "Pesan galat sama untuk email yang tidak terdaftar dan kata sandi yang salah. Setelah 5 kali salah dari satu alamat, alamat itu ditahan 1 menit untuk email tersebut, lalu 5 dan 15 menit; setelah 50 kali salah dari semua alamat, akun ditahan 15 menit. Penahanan juga berlaku untuk email yang tidak terdaftar, dan percobaan selama ditahan tidak dihitung. Sesi lama pada permintaan yang sama dicabut dan diganti sesi baru.",
    request_body(content = LoginRequest, example = json!(examples::login_request())),
    responses(
        (
            status = 200,
            description = "Berhasil masuk. Cookie sesi baru dikirim lewat Set-Cookie.",
            body = CurrentUserEnvelope,
            headers(("Set-Cookie" = String, description = "pandu_session=<token>; HttpOnly; SameSite=Lax; Path=/")),
            example = json!(examples::current_user())
        ),
        InvalidBodyResponse,
        InvalidCredentialsResponse,
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        RateLimitedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all)]
pub async fn login(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    headers: HeaderMap,
    ApiJson(request): ApiJson<LoginRequest>,
) -> Result<Response, ApiError> {
    let signed_in = state
        .auth
        .login(LoginCommand {
            email: request.email,
            password: request.password,
            client_ip,
            previous_sessions: read_session_tokens(&headers),
        })
        .await?;
    Ok(signed_in_response(
        StatusCode::OK,
        &signed_in,
        state.cookie_secure,
    ))
}
