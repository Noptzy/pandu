pub mod dto;
mod examples;
mod handlers;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::owner_routes::owner_routes;
use crate::state::AppState;

pub fn routes() -> OpenApiRouter<AppState> {
    owner_routes(OpenApiRouter::new().routes(routes!(
        handlers::get::get_business,
        handlers::update::update_business,
        handlers::delete::delete_business
    )))
}
