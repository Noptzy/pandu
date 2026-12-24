use utoipa::IntoResponses;

use super::details::ProblemDetails;

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Isian di alamat belum benar. Daftar `errors` menyebut isian yang bermasalah.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Jenis usaha tidak dikenal. Pilih coffee atau eatery.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "query.profile",
            "code": "UNKNOWN_PROFILE",
            "detail": "Jenis usaha tidak dikenal. Pilih coffee atau eatery."
        }]
    })
)]
pub struct InvalidInputResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 404,
    description = "Area dengan nomor itu tidak ada.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Not Found",
        "status": 404,
        "detail": "Area dengan nomor 99 tidak ditemukan. Pilih area dari daftar.",
        "code": "NOT_FOUND",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
    })
)]
pub struct AreaNotFoundResponse(pub ProblemDetails);

#[derive(IntoResponses)]
pub enum ServiceErrorResponses {
    #[response(
        status = 503,
        description = "Data sedang tidak bisa dijangkau atau permintaan melewati batas waktu. Header Retry-After berisi jumlah detik yang disarankan sebelum mencoba lagi; jawaban ini tidak disimpan di cache.",
        headers(("Retry-After" = u32, description = "Detik yang disarankan sebelum mencoba lagi")),
        content_type = "application/problem+json",
        example = json!({
            "type": "about:blank",
            "title": "Service Unavailable",
            "status": 503,
            "detail": "Data sedang tidak bisa dijangkau. Coba lagi sebentar lagi.",
            "code": "UNAVAILABLE",
            "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
        })
    )]
    Unavailable(ProblemDetails),
    #[response(
        status = 500,
        description = "Terjadi masalah di sisi server. Rincian teknis tidak pernah dikirim ke pengguna.",
        content_type = "application/problem+json",
        example = json!({
            "type": "about:blank",
            "title": "Internal Server Error",
            "status": 500,
            "detail": "Terjadi masalah di sisi kami. Coba lagi nanti.",
            "code": "INTERNAL_ERROR",
            "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
        })
    )]
    Internal(ProblemDetails),
}
