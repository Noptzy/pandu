use axum::{Json, extract::State};
use tracing::instrument;

use crate::area::area_id::parse_area_id;
use crate::area::dto::{AreaDetailEnvelope, AreaDetailResponse, ProfileCode};
use crate::area::examples;
use crate::area::query::ProfileQuery;
use crate::extract::{ApiPath, ApiQuery};
use crate::problem::{ApiError, AreaNotFoundResponse, InvalidInputResponse, ServiceErrorResponses};
use crate::state::AppState;

const ID_LOCATION: &str = "path.id";

#[utoipa::path(
    get,
    path = "/areas/{id}",
    operation_id = "getArea",
    tag = "areas",
    summary = "Rincian satu kecamatan",
    description = "Skor, vonis, tingkat keyakinan, enam faktor beserta bobot dan kontribusinya, alasan, risiko, angka ringkas, dan kepadatan F&B satu kecamatan.",
    params(
        ("id" = i16, Path, description = "Nomor kecamatan, antara 0 dan 32767.", example = 15, minimum = 0),
        ("profile" = ProfileCode, Query, description = "Jenis usaha yang dinilai: coffee (kedai kopi) atau eatery (warung makan).", example = "coffee")
    ),
    responses(
        (status = 200, description = "Rincian kecamatan.", body = AreaDetailEnvelope, example = json!(examples::detail())),
        InvalidInputResponse,
        AreaNotFoundResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all)]
pub async fn get_area(
    State(state): State<AppState>,
    ApiPath(raw_id): ApiPath<String>,
    ApiQuery(query): ApiQuery<ProfileQuery>,
) -> Result<Json<AreaDetailEnvelope>, ApiError> {
    let id = parse_area_id(&raw_id, ID_LOCATION).map_err(ApiError::invalid)?;
    let profile = query.into_profile()?;
    let detail = state.areas.get(id, &profile).await?;
    Ok(Json(AreaDetailEnvelope {
        data: AreaDetailResponse::from(&detail),
    }))
}
