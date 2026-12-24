use axum::{extract::State, http::HeaderMap, response::Response};
use tracing::instrument;

use crate::map::dto::AreaFeatureCollection;
use crate::map::examples;
use crate::problem::{ApiError, ServiceErrorResponses};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/map/areas",
    operation_id = "getMapAreas",
    tag = "map",
    summary = "Batas 30 kecamatan",
    description = "GeoJSON FeatureCollection berisi satu fitur Polygon per kecamatan, dengan `id` dan properti `id` serta `name`. Dipakai peta untuk mewarnai kecamatan dari skor di `/areas`. Data bersifat statis: dikirim dengan ETag dan Cache-Control satu hari (harus divalidasi ulang setelahnya); kirim `If-None-Match` untuk mendapat 304. Bila datanya belum terisi, jawabannya 503 dan tidak disimpan di cache.",
    params(("If-None-Match" = Option<String>, Header, description = "ETag yang sudah dimiliki klien. Jika masih sama, server menjawab 304 tanpa isi.")),
    responses(
        (
            status = 200,
            description = "Batas semua kecamatan.",
            body = AreaFeatureCollection,
            content_type = "application/geo+json",
            headers(
                ("ETag" = String, description = "Penanda versi data."),
                ("Cache-Control" = String, description = "public, max-age=86400, must-revalidate")
            ),
            example = json!(examples::areas())
        ),
        (
            status = 304,
            description = "Data belum berubah sejak ETag yang dikirim.",
            headers(
                ("ETag" = String, description = "Penanda versi data."),
                ("Cache-Control" = String, description = "public, max-age=86400, must-revalidate")
            )
        ),
        ServiceErrorResponses
    )
)]
#[instrument(skip_all)]
pub async fn get_map_areas(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    Ok(state.map.areas().await?.respond(&headers))
}
