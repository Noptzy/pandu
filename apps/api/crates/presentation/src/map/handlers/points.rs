use axum::{extract::State, http::HeaderMap, response::Response};
use tracing::instrument;

use crate::map::dto::PointFeatureCollection;
use crate::map::examples;
use crate::problem::{ApiError, ServiceErrorResponses};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/map/points",
    operation_id = "getMapPoints",
    tag = "map",
    summary = "Titik F&B dan penarik keramaian",
    description = "Satu GeoJSON FeatureCollection berisi semua titik. Setiap fitur bergeometri Point dengan properti `layer` (`fnb` atau `crowd_puller`), `kind` (cafe, restaurant, snack untuk F&B; campus, office, mall, school untuk penarik keramaian), dan `name`. Titik F&B muncul lebih dulu. Data bersifat statis: dikirim dengan ETag dan Cache-Control satu hari (harus divalidasi ulang setelahnya); kirim `If-None-Match` untuk mendapat 304. Bila datanya belum terisi, jawabannya 503 dan tidak disimpan di cache.",
    params(("If-None-Match" = Option<String>, Header, description = "ETag yang sudah dimiliki klien. Jika masih sama, server menjawab 304 tanpa isi.")),
    responses(
        (
            status = 200,
            description = "Seluruh titik peta.",
            body = PointFeatureCollection,
            content_type = "application/geo+json",
            headers(
                ("ETag" = String, description = "Penanda versi data."),
                ("Cache-Control" = String, description = "public, max-age=86400, must-revalidate")
            ),
            example = json!(examples::points())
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
pub async fn get_map_points(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    Ok(state.map.points().await?.respond(&headers))
}
