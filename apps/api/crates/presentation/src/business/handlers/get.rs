use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::business::dto::{BusinessEnvelope, BusinessResponse};
use crate::business::examples;
use crate::problem::{
    ApiError, BusinessNotFoundResponse, ForbiddenResponse, ServiceErrorResponses,
    UnauthorizedResponse,
};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/business",
    operation_id = "getBusiness",
    tag = "business",
    summary = "Profil usaha milik pengguna",
    description = "Selalu usaha milik pengguna yang sedang masuk; tidak ada nomor usaha di alamat, jadi usaha pemilik lain tidak bisa diminta. Sebelum sambutan dijawab, jawabannya `null`, `customers` kosong, dan `onboarded` false.",
    security(("cookieAuth" = [])),
    responses(
        (
            status = 200,
            description = "Profil usaha.",
            body = BusinessEnvelope,
            example = json!(examples::business())
        ),
        UnauthorizedResponse,
        ForbiddenResponse,
        BusinessNotFoundResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn get_business(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
) -> Result<Json<BusinessEnvelope>, ApiError> {
    let view = state.business.get(&owner).await?;
    Ok(Json(BusinessEnvelope {
        data: BusinessResponse::from(&view),
    }))
}
