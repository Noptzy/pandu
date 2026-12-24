use axum::{Json, extract::State, http::StatusCode};
use pandu_application::auth::ForgotPasswordCommand;
use tracing::instrument;

use crate::auth::dto::{AcceptedEnvelope, ForgotPasswordRequest};
use crate::auth::examples;
use crate::extract::{ApiJson, ClientIp};
use crate::problem::{
    ApiError, ForbiddenResponse, InvalidBodyResponse, RateLimitedResponse, ServiceErrorResponses,
    UnsupportedMediaTypeResponse,
};
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/auth/forgot-password",
    operation_id = "requestPasswordReset",
    tag = "auth",
    summary = "Minta tautan atur ulang kata sandi",
    description = "Mengirim tautan atur ulang kata sandi ke email bila email itu terdaftar. Jawabannya selalu sama, 202 dengan isi yang sama, baik email terdaftar maupun tidak, supaya daftar pengguna tidak bisa ditebak; email dikirim di belakang layar. Tautan berlaku 30 menit dan hanya bisa dipakai sekali; meminta lagi membatalkan tautan sebelumnya. Dibatasi 5 permintaan per email dan 10 per alamat IP setiap jam: permintaan berlebih untuk satu email tetap dijawab 202 tanpa mengirim email, sedangkan batas per IP dijawab 429.",
    request_body(content = ForgotPasswordRequest, example = json!(examples::forgot_password_request())),
    responses(
        (
            status = 202,
            description = "Permintaan diterima. Jika email terdaftar, tautan dikirim sebentar lagi.",
            body = AcceptedEnvelope,
            example = json!(examples::accepted())
        ),
        InvalidBodyResponse,
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        RateLimitedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all)]
pub async fn forgot_password(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    ApiJson(request): ApiJson<ForgotPasswordRequest>,
) -> Result<(StatusCode, Json<AcceptedEnvelope>), ApiError> {
    state
        .recovery
        .forgot_password(ForgotPasswordCommand {
            email: request.email,
            client_ip,
        })
        .await?;
    Ok((StatusCode::ACCEPTED, Json(AcceptedEnvelope::accepted())))
}
