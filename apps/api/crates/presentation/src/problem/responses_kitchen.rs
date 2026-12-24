use utoipa::IntoResponses;

use super::details::ProblemDetails;

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Isian menu belum benar. Daftar `errors` menyebut isian yang bermasalah.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Modal per porsi tidak boleh melebihi harga jual.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.cost",
            "code": "COST_ABOVE_PRICE",
            "detail": "Modal per porsi tidak boleh melebihi harga jual."
        }]
    })
)]
pub struct InvalidMenuResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Isian penjualan belum benar, atau menunya tidak ada di daftar.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Tanggal penjualan tidak boleh di masa depan.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.date",
            "code": "DATE_IN_FUTURE",
            "detail": "Tanggal penjualan tidak boleh di masa depan."
        }]
    })
)]
pub struct InvalidSaleResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Pilihan halaman, urutan, atau saringan di alamat belum benar.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Pilih 10, 20, 50, atau 100 baris per halaman.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "query.pageSize",
            "code": "PAGE_SIZE_INVALID",
            "detail": "Pilih 10, 20, 50, atau 100 baris per halaman."
        }]
    })
)]
pub struct InvalidListQueryResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "File ditolak: kosong, terlalu besar, lebih dari 5.000 baris, format tidak didukung, rusak, atau kolomnya tidak lengkap.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "File terlalu besar. Maksimal 2 MB.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.contentBase64",
            "code": "FILE_TOO_LARGE",
            "detail": "File terlalu besar. Maksimal 2 MB."
        }]
    })
)]
pub struct ImportRejectedResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Token pratinjau tidak berlaku: salah, sudah dipakai, kedaluwarsa, atau milik usaha lain.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Pratinjau file sudah tidak berlaku. Unggah lagi filenya.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.token",
            "code": "IMPORT_TOKEN_INVALID",
            "detail": "Pratinjau file sudah tidak berlaku. Unggah lagi filenya."
        }]
    })
)]
pub struct ImportTokenResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 422,
    description = "Pilihan bobot belum benar atau totalnya bukan 100.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Unprocessable Entity",
        "status": 422,
        "detail": "Total bobot harus tepat 100. Sekarang 90.",
        "code": "VALIDATION_FAILED",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.weights",
            "code": "WEIGHT_TOTAL_INVALID",
            "detail": "Total bobot harus tepat 100. Sekarang 90."
        }]
    })
)]
pub struct InvalidWeightsResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 409,
    description = "Nama menu sudah dipakai menu lain di usaha yang sama, tanpa membedakan huruf besar kecil.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Conflict",
        "status": 409,
        "detail": "Nama menu ini sudah ada di daftarmu. Pakai nama lain.",
        "code": "CONFLICT",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.name",
            "code": "NAME_TAKEN",
            "detail": "Nama menu ini sudah ada di daftarmu. Pakai nama lain."
        }]
    })
)]
pub struct MenuNameTakenResponse(pub ProblemDetails);

#[derive(IntoResponses)]
#[response(
    status = 409,
    description = "Daftar menu berubah sejak pratinjau dibuat; tidak ada baris yang disimpan.",
    content_type = "application/problem+json",
    example = json!({
        "type": "about:blank",
        "title": "Conflict",
        "status": 409,
        "detail": "Daftar menu berubah sejak file dibaca. Unggah lagi filenya.",
        "code": "CONFLICT",
        "requestId": "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "errors": [{
            "location": "body.token",
            "code": "MENU_CHANGED",
            "detail": "Daftar menu berubah sejak file dibaca. Unggah lagi filenya."
        }]
    })
)]
pub struct MenuChangedResponse(pub ProblemDetails);
