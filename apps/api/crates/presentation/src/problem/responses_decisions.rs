use utoipa::IntoResponses;

use super::details::ProblemDetails;

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Nilai `status` di alamat tidak dikenal.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Pilihan status tidak dikenal. Pilih pending atau decided.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "query.status",
            "code": "UNKNOWN_STATUS",
            "detail": "Pilihan status tidak dikenal. Pilih pending atau decided."
        }]
    })
)]
pub struct InvalidStatusResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 404,
    description = "Permintaan itu tidak ada atau milik usaha lain.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Not Found",
        "status": 404,
        "detail": "Permintaan tidak ditemukan. Muat ulang daftar persetujuan lalu coba lagi.",
        "code": "NOT_FOUND",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
    })
)]
pub struct ApprovalNotFoundResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 409,
    description = "Permintaan sudah diputuskan (`ALREADY_DECIDED`), atau aksinya tidak bisa dijalankan (`ACTION_UNAVAILABLE`, `PLAN_MENU_GONE`) sehingga tetap menunggu.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Conflict",
        "status": 409,
        "detail": "Permintaan ini sudah diputuskan. Muat ulang halaman untuk melihat hasilnya.",
        "code": "CONFLICT",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "path.id",
            "code": "ALREADY_DECIDED",
            "detail": "Permintaan ini sudah diputuskan. Muat ulang halaman untuk melihat hasilnya."
        }]
    })
)]
pub struct ApprovalConflictResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Isian belum benar. Daftar `errors` menyebut isian yang bermasalah.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Kecamatan tidak ditemukan. Pilih kecamatan dari daftar.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.areaId",
            "code": "AREA_UNKNOWN",
            "detail": "Kecamatan tidak ditemukan. Pilih kecamatan dari daftar."
        }]
    })
)]
pub struct InvalidWatchlistResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 409,
    description = "Area itu sudah disimpan untuk jenis usaha yang sama.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Conflict",
        "status": 409,
        "detail": "Area ini sudah ada di daftar incaran untuk jenis usaha itu.",
        "code": "CONFLICT",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.areaId",
            "code": "ALREADY_SAVED",
            "detail": "Area ini sudah ada di daftar incaran untuk jenis usaha itu."
        }]
    })
)]
pub struct AlreadySavedResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 404,
    description = "Item itu tidak ada atau milik usaha lain.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Not Found",
        "status": 404,
        "detail": "Incaran tidak ditemukan. Muat ulang daftar incaran lalu coba lagi.",
        "code": "NOT_FOUND",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"
    })
)]
pub struct WatchlistNotFoundResponse(pub ProblemDetails);
