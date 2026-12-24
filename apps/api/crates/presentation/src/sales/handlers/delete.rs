use axum::{Extension, extract::State, http::StatusCode};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;
use uuid::Uuid;

use crate::extract::ApiPath;
use crate::problem::{
    ApiError, ForbiddenResponse, InvalidInputResponse, SaleNotFoundResponse, ServiceErrorResponses,
    UnauthorizedResponse, UnsupportedMediaTypeResponse,
};
use crate::state::AppState;

#[utoipa::path(
    delete,
    path = "/sales/{id}",
    operation_id = "deleteSale",
    tag = "sales",
    summary = "Hapus satu penjualan",
    description = "Menghapus satu baris penjualan milik usaha ini.",
    security(("cookieAuth" = [])),
    params(("id" = Uuid, Path, description = "Nomor penjualan.")),
    responses(
        (status = 204, description = "Penjualan dihapus."),
        UnauthorizedResponse,
        ForbiddenResponse,
        SaleNotFoundResponse,
        UnsupportedMediaTypeResponse,
        InvalidInputResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id, target_id = %id))]
pub async fn delete_sale(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.sales.delete(&owner, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
