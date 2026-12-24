use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::business::dto::{BusinessEnvelope, BusinessResponse, UpdateBusinessRequest};
use crate::business::examples;
use crate::extract::ApiJson;
use crate::problem::{
    ApiError, BusinessNotFoundResponse, ForbiddenResponse, InvalidBodyResponse,
    ServiceErrorResponses, UnauthorizedResponse, UnsupportedMediaTypeResponse,
};
use crate::state::AppState;

#[utoipa::path(
    put,
    path = "/business",
    operation_id = "updateBusiness",
    tag = "business",
    summary = "Simpan nama usaha dan jawaban sambutan",
    description = "Mengganti seluruh nama usaha dan jawaban sambutan sekaligus. `stage`: baru, jalan, atau cabang. `areaId`: nomor kecamatan, wajib untuk jalan dan cabang dan harus null untuk baru. `fnbType`: kopi, makan, minuman, roti, camilan, atau online. `customers`: nol sampai empat dari mahasiswa, pekerja_kantor, keluarga, wisatawan. `priceRange`: ekonomis, menengah, atau premium. Setelah berhasil `onboarded` menjadi true.",
    security(("cookieAuth" = [])),
    request_body(content = UpdateBusinessRequest, example = json!(examples::update_request())),
    responses(
        (
            status = 200,
            description = "Profil usaha setelah disimpan.",
            body = BusinessEnvelope,
            example = json!(examples::business())
        ),
        InvalidBodyResponse,
        UnauthorizedResponse,
        ForbiddenResponse,
        BusinessNotFoundResponse,
        UnsupportedMediaTypeResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn update_business(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiJson(request): ApiJson<UpdateBusinessRequest>,
) -> Result<Json<BusinessEnvelope>, ApiError> {
    let view = state.business.update(&owner, request.into()).await?;
    Ok(Json(BusinessEnvelope {
        data: BusinessResponse::from(&view),
    }))
}
