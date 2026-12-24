use axum::{extract::State, http::StatusCode};
use pandu_application::auth::ResetPasswordCommand;
use tracing::instrument;

use crate::auth::dto::ResetPasswordRequest;
use crate::auth::examples;
use crate::extract::{ApiJson, ClientIp};
use crate::problem::{
    ApiError, ForbiddenResponse, RateLimitedResponse, ResetRejectedResponse, ServiceErrorResponses,
    UnsupportedMediaTypeResponse,
};
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/auth/reset-password",
    operation_id = "resetPassword",
    tag = "auth",
    summary = "Atur ulang kata sandi dengan tautan dari email",
    description = "Memakai `token` dari tautan email untuk menyimpan kata sandi baru (12 sampai 128 karakter). Token berlaku 30 menit dan hanya sekali pakai. Setelah berhasil, semua sesi akun dicabut, penahanan masuk dibersihkan, dan email pemberitahuan dikirim; pengguna perlu masuk lagi. Token yang salah, kedaluwarsa, atau sudah dipakai dijawab 422 dengan kode `RESET_TOKEN_INVALID`.",
    request_body(content = ResetPasswordRequest, example = json!(examples::reset_password_request())),
    responses(
        (status = 204, description = "Kata sandi diganti dan semua sesi dicabut."),
        ResetRejectedResponse,
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        RateLimitedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all)]
pub async fn reset_password(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    ApiJson(request): ApiJson<ResetPasswordRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .recovery
        .reset_password(ResetPasswordCommand {
            token: request.token,
            password: request.password,
            client_ip,
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
