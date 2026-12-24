use axum::{Json, extract::State};
use tracing::instrument;

use crate::area::dto::{AreaListEnvelope, AreaSummaryResponse, ProfileCode};
use crate::area::examples;
use crate::area::query::ProfileQuery;
use crate::extract::ApiQuery;
use crate::problem::{ApiError, InvalidInputResponse, ServiceErrorResponses};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/areas",
    operation_id = "listAreas",
    tag = "areas",
    summary = "Peringkat 30 kecamatan",
    description = "Daftar seluruh kecamatan Kota Bandung untuk satu jenis usaha, diurutkan dari peringkat 1. Skor, peringkat, kelas warna, dan vonis dihitung di server.",
    params(("profile" = ProfileCode, Query, description = "Jenis usaha yang dinilai: coffee (kedai kopi) atau eatery (warung makan).", example = "coffee")),
    responses(
        (status = 200, description = "Tiga puluh kecamatan, peringkat 1 lebih dulu.", body = AreaListEnvelope, example = json!(examples::list())),
        InvalidInputResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all)]
pub async fn list_areas(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<ProfileQuery>,
) -> Result<Json<AreaListEnvelope>, ApiError> {
    let profile = query.into_profile()?;
    let areas = state.areas.list(&profile).await?;
    Ok(Json(AreaListEnvelope {
        data: areas.iter().map(AreaSummaryResponse::from).collect(),
    }))
}
