use utoipa::IntoResponses;

use super::details::ProblemDetails;

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Kata sandi baru belum memenuhi aturan (`PASSWORD_TOO_SHORT`, `PASSWORD_TOO_LONG`, `PASSWORD_REQUIRED`) atau tautan sudah tidak berlaku (`RESET_TOKEN_INVALID`: salah, kedaluwarsa, atau sudah dipakai).",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Tautan atur ulang kata sandi sudah tidak berlaku. Minta tautan baru lewat halaman lupa kata sandi.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.token",
            "code": "RESET_TOKEN_INVALID",
            "detail": "Tautan atur ulang kata sandi sudah tidak berlaku. Minta tautan baru lewat halaman lupa kata sandi."
        }]
    })
)]
pub struct ResetRejectedResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Nama usaha yang diketik belum sama dengan nama usaha (`CONFIRM_MISMATCH`). Perbandingan dilakukan setelah spasi di awal dan akhir dibuang, dan huruf besar kecil dibedakan.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Nama usaha yang diketik belum sama. Ketik persis seperti nama usahamu.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.confirmName",
            "code": "CONFIRM_MISMATCH",
            "detail": "Nama usaha yang diketik belum sama. Ketik persis seperti nama usahamu."
        }]
    })
)]
pub struct ConfirmMismatchResponse(pub ProblemDetails);
