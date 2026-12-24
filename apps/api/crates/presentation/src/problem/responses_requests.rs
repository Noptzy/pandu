use utoipa::IntoResponses;

use super::details::ProblemDetails;

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Belum ada menu (`NO_MENU`), atau semua jumlah produksinya nol (`NOTHING_TO_PRODUCE`). Tidak ada permintaan yang dibuat.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Belum ada yang perlu diproduksi untuk besok. Catat penjualan terbaru atau periksa stok menu.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.items",
            "code": "NOTHING_TO_PRODUCE",
            "detail": "Belum ada yang perlu diproduksi untuk besok. Catat penjualan terbaru atau periksa stok menu."
        }]
    })
)]
pub struct PlanRequestRejectedResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Tidak ada penjualan ganda, jadi tidak ada permintaan yang dibuat.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Tidak ada baris penjualan ganda untuk dihapus.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.saleIds",
            "code": "NO_DUPLICATES",
            "detail": "Tidak ada baris penjualan ganda untuk dihapus."
        }]
    })
)]
pub struct NoDuplicatesResponse(pub ProblemDetails);
