use axum::{Extension, Json, extract::State, http::StatusCode};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::extract::ApiJson;
use crate::menu::dto::{CreateMenuItemRequest, MenuItemEnvelope, MenuItemResponse};
use crate::menu::examples;
use crate::problem::{
    ApiError, ForbiddenResponse, InvalidMenuResponse, MenuNameTakenResponse, ServiceErrorResponses,
    UnauthorizedResponse, UnsupportedMediaTypeResponse,
};
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/menu",
    operation_id = "createMenuItem",
    tag = "menu",
    summary = "Tambah menu",
    description = "Menyimpan menu baru. `price` dan `cost` rupiah bulat lebih dari 0 dan `cost` tidak boleh melebihi `price`. `category` bawaan lainnya, `unit` bawaan porsi. Nama unik tanpa membedakan huruf besar kecil. Maksimal 500 menu per usaha.",
    security(("cookieAuth" = [])),
    request_body(content = CreateMenuItemRequest, example = json!(examples::create_request())),
    responses(
        (status = 201, description = "Menu tersimpan.", body = MenuItemEnvelope, example = json!(examples::menu_item())),
        UnauthorizedResponse,
        ForbiddenResponse,
        MenuNameTakenResponse,
        UnsupportedMediaTypeResponse,
        InvalidMenuResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn create_menu_item(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiJson(request): ApiJson<CreateMenuItemRequest>,
) -> Result<(StatusCode, Json<MenuItemEnvelope>), ApiError> {
    let view = state.menu.create(&owner, request.into()).await?;
    Ok((
        StatusCode::CREATED,
        Json(MenuItemEnvelope {
            data: MenuItemResponse::from(&view),
        }),
    ))
}
