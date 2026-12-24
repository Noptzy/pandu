use utoipa::IntoResponses;

use super::details::ProblemDetails;

#[derive(IntoResponses)]
#[response(
    status = 401,
    description = "Belum masuk, cookie sesi tidak ada, palsu, atau sudah berakhir.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unauthorized",
        "status": 401,
        "detail": "Kamu belum masuk atau sesi sudah berakhir. Masuk lagi untuk melanjutkan.",
        "code": "UNAUTHORIZED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
    })
)]
pub struct UnauthorizedResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 401,
    description = "Email atau kata sandi salah. Pesannya sama untuk email yang tidak terdaftar.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unauthorized",
        "status": 401,
        "detail": "Email atau kata sandi salah. Periksa lagi lalu coba masuk kembali.",
        "code": "UNAUTHORIZED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
    })
)]
pub struct InvalidCredentialsResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 403,
    description = "Permintaan yang mengubah data harus datang dari alamat aplikasi PANDU (header Origin).",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Forbidden",
        "status": 403,
        "detail": "Permintaan ini tidak diizinkan.",
        "code": "FORBIDDEN",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
    })
)]
pub struct ForbiddenResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 409,
    description = "Email sudah terdaftar.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Conflict",
        "status": 409,
        "detail": "Email ini sudah terdaftar. Masuk, atau pakai email lain.",
        "code": "CONFLICT",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.email",
            "code": "EMAIL_TAKEN",
            "detail": "Email ini sudah terdaftar. Masuk, atau pakai email lain."
        }]
    })
)]
pub struct ConflictResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 429,
    description = "Terlalu banyak percobaan. Header Retry-After berisi jumlah detik yang harus ditunggu.",
    headers(("Retry-After" = u32, description = "Detik yang harus ditunggu sebelum mencoba lagi")),
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Too Many Requests",
        "status": 429,
        "detail": "Terlalu banyak percobaan. Coba lagi dalam 1 menit.",
        "code": "TOO_MANY_REQUESTS",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
    })
)]
pub struct RateLimitedResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 415,
    description = "Permintaan yang mengubah data harus memakai Content-Type application/json.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unsupported Media Type",
        "status": 415,
        "detail": "Permintaan tidak bisa dibaca. Muat ulang halaman lalu coba lagi.",
        "code": "BAD_REQUEST",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
    })
)]
pub struct UnsupportedMediaTypeResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 404,
    description = "Akun ini tidak punya usaha.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Not Found",
        "status": 404,
        "detail": "Usaha tidak ditemukan. Masuk lagi, atau hubungi kami bila terus terjadi.",
        "code": "NOT_FOUND",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
    })
)]
pub struct BusinessNotFoundResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Isian belum benar. Daftar `errors` menyebut isian yang bermasalah.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Kata sandi minimal 12 karakter.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.password",
            "code": "PASSWORD_TOO_SHORT",
            "detail": "Kata sandi minimal 12 karakter."
        }]
    })
)]
pub struct InvalidBodyResponse(pub ProblemDetails);
