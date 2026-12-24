pub mod dto;
mod examples;
mod handlers;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::owner_routes::owner_routes;
use crate::state::AppState;

pub fn routes() -> OpenApiRouter<AppState> {
    owner_routes(
        OpenApiRouter::new()
            .routes(routes!(
                handlers::list::list_menu,
                handlers::create::create_menu_item
            ))
            .routes(routes!(
                handlers::update::update_menu_item,
                handlers::delete::delete_menu_item
            )),
    )
}
