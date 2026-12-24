use utoipa::IntoResponses;

use super::details::ProblemDetails;

#[derive(IntoResponses)]
#[response(
    status = 404,
    description = "Menu tidak ada, atau milik usaha lain.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Not Found",
        "status": 404,
        "detail": "Menu ini tidak ada lagi. Muat ulang halaman untuk melihat daftar terbaru.",
        "code": "NOT_FOUND",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
    })
)]
pub struct MenuItemNotFoundResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 404,
    description = "Penjualan tidak ada, atau milik usaha lain.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Not Found",
        "status": 404,
        "detail": "Penjualan ini tidak ada lagi. Muat ulang halaman untuk melihat daftar terbaru.",
        "code": "NOT_FOUND",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
    })
)]
pub struct SaleNotFoundResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 413,
    description = "Isi permintaan melewati batas 3 MB untuk unggah file.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Payload Too Large",
        "status": 413,
        "detail": "Isi permintaan terlalu besar.",
        "code": "BAD_REQUEST",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
    })
)]
pub struct PayloadTooLargeResponse(pub ProblemDetails);
