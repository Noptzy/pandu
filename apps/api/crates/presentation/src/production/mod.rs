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
                handlers::weights::get_production_weights,
                handlers::set_weights::set_production_weights
            ))
            .routes(routes!(handlers::priority::get_production_priority))
            .routes(routes!(
                handlers::plan::get_production_plan,
                handlers::request_plan::request_production_plan
            )),
    )
}
