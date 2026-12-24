use axum::{Json, extract::State};
use tracing::instrument;

use crate::area::dto::{ComparisonEnvelope, ComparisonResponse, ProfileCode};
use crate::area::examples;
use crate::area::query::CompareQuery;
use crate::extract::ApiQuery;
use crate::problem::{ApiError, AreaNotFoundResponse, InvalidInputResponse, ServiceErrorResponses};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/areas/compare",
    operation_id = "compareAreas",
    tag = "areas",
    summary = "Bandingkan dua sampai tiga kecamatan",
    description = "Rincian setiap kecamatan yang dipilih, pemenangnya, faktor terkuat dan terlemah pemenang, serta ringkasan satu kalimat.",
    params(
        ("ids" = String, Query, description = "Nomor kecamatan dipisah koma, dua sampai tiga nomor yang berbeda.", example = "1,12"),
        ("profile" = ProfileCode, Query, description = "Jenis usaha yang dinilai: coffee (kedai kopi) atau eatery (warung makan).", example = "coffee")
    ),
    responses(
        (status = 200, description = "Hasil perbandingan.", body = ComparisonEnvelope, example = json!(examples::comparison())),
        InvalidInputResponse,
        AreaNotFoundResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all)]
pub async fn compare_areas(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<CompareQuery>,
) -> Result<Json<ComparisonEnvelope>, ApiError> {
    let request = query.into_request()?;
    let result = state.areas.compare(&request.ids, &request.profile).await?;
    Ok(Json(ComparisonEnvelope {
        data: ComparisonResponse::try_from(&result)?,
    }))
}
