use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;
use uuid::Uuid;

use crate::extract::{ApiJson, ApiPath};
use crate::menu::dto::{MenuItemEnvelope, MenuItemResponse, UpdateMenuItemRequest};
use crate::menu::examples;
use crate::problem::{
    ApiError, ForbiddenResponse, InvalidMenuResponse, MenuItemNotFoundResponse,
    MenuNameTakenResponse, ServiceErrorResponses, UnauthorizedResponse,
    UnsupportedMediaTypeResponse,
};
use crate::state::AppState;

#[utoipa::path(
    patch,
    path = "/menu/{id}",
    operation_id = "updateMenuItem",
    tag = "menu",
    summary = "Ubah menu",
    description = "Hanya isian yang dikirim yang diubah; hasil gabungannya diperiksa dengan aturan yang sama seperti saat menambah.",
    security(("cookieAuth" = [])),
    params(("id" = Uuid, Path, description = "Nomor menu.")),
    request_body(content = UpdateMenuItemRequest, example = json!(examples::update_request())),
    responses(
        (status = 200, description = "Menu setelah diubah.", body = MenuItemEnvelope, example = json!(examples::menu_item())),
        UnauthorizedResponse,
        ForbiddenResponse,
        MenuItemNotFoundResponse,
        MenuNameTakenResponse,
        UnsupportedMediaTypeResponse,
        InvalidMenuResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id, target_id = %id))]
pub async fn update_menu_item(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(request): ApiJson<UpdateMenuItemRequest>,
) -> Result<Json<MenuItemEnvelope>, ApiError> {
    let view = state.menu.update(&owner, id, request.into()).await?;
    Ok(Json(MenuItemEnvelope {
        data: MenuItemResponse::from(&view),
    }))
}
