use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::problem::{ApiError, ServiceErrorResponses, UnauthorizedResponse};
use crate::sales::dto::{DuplicateSalesEnvelope, DuplicateSalesResponse};
use crate::sales::examples;
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/sales/duplicates",
    operation_id = "listDuplicateSales",
    tag = "sales",
    summary = "Penjualan ganda",
    description = "Salinan berlebih: baris dengan tanggal, menu, jumlah, dan pendapatan yang sama persis selain baris yang pertama dicatat. `count` menghitung semuanya, `rows` paling banyak 500. Daftar ini hanya membaca; penghapusan butuh persetujuan pemilik.",
    security(("cookieAuth" = [])),
    responses(
        (status = 200, description = "Salinan berlebih.", body = DuplicateSalesEnvelope, example = json!(examples::duplicates())),
        UnauthorizedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn list_duplicate_sales(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
) -> Result<Json<DuplicateSalesEnvelope>, ApiError> {
    let found = state.sales.duplicates(&owner).await?;
    Ok(Json(DuplicateSalesEnvelope {
        data: DuplicateSalesResponse::from(&found),
    }))
}
