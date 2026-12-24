pub mod area_id;
pub mod dto;
mod example_rows;
mod examples;
mod handlers;
pub mod query;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::list::list_areas))
        .routes(routes!(handlers::compare::compare_areas))
        .routes(routes!(handlers::get::get_area))
}
