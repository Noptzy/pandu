use std::future::{Ready, ready};

use axum::http::StatusCode;

use crate::problem::{
    ForbiddenResponse, ServiceErrorResponses, UnauthorizedResponse, UnsupportedMediaTypeResponse,
};

#[utoipa::path(
    post,
    path = "/auth/activity",
    operation_id = "recordActivity",
    tag = "auth",
    summary = "Perpanjang sesi karena pengguna sedang aktif",
    description = "Permintaan baca (GET) tidak memperpanjang sesi. Web memanggil ini paling sering sekali per 60 detik saat pengguna benar-benar memakai halaman; tanpa aktivitas, sesi berakhir setelah 30 menit dan paling lama 12 jam. Permintaan yang mengubah data juga memperpanjang sesi. Tetap membutuhkan `Origin` dan `Content-Type: application/json`.",
    security(("cookieAuth" = [])),
    responses(
        (status = 204, description = "Sesi diperpanjang."),
        UnauthorizedResponse,
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        ServiceErrorResponses
    )
)]
pub fn record_activity() -> Ready<StatusCode> {
    ready(StatusCode::NO_CONTENT)
}
