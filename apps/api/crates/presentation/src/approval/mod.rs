pub mod dto;
mod examples;
mod handlers;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::owner_routes::owner_routes;
use crate::state::AppState;

pub fn routes() -> OpenApiRouter<AppState> {
    owner_routes(
        OpenApiRouter::new()
            .routes(routes!(handlers::list::list_approvals))
            .routes(routes!(handlers::approve::approve_approval))
            .routes(routes!(handlers::reject::reject_approval)),
    )
}
