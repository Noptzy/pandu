use utoipa::IntoResponses;

use super::details::ProblemDetails;

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Pesan, jenis usaha, atau nomor percakapan belum benar. Daftar `errors` menyebut isian yang bermasalah.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Pesan maksimal 500 karakter. Persingkat pertanyaanmu.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.message",
            "code": "MESSAGE_TOO_LONG",
            "detail": "Pesan maksimal 500 karakter. Persingkat pertanyaanmu."
        }]
    })
)]
pub struct InvalidMessageResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 404,
    description = "Percakapan tidak ada, atau milik usaha lain.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Not Found",
        "status": 404,
        "detail": "Percakapan tidak ditemukan. Muat ulang halaman lalu mulai percakapan baru.",
        "code": "NOT_FOUND",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
    })
)]
pub struct ConversationNotFoundResponse(pub ProblemDetails);
