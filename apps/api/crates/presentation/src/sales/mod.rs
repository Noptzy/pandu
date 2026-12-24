pub mod dto;
mod examples;
mod handlers;

use axum::extract::DefaultBodyLimit;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::owner_routes::owner_routes;
use crate::state::AppState;

pub const PREVIEW_BODY_LIMIT: usize = 3 * 1024 * 1024;

pub fn routes() -> OpenApiRouter<AppState> {
    let preview = OpenApiRouter::new()
        .routes(routes!(handlers::preview::preview_sales_import))
        .layer(DefaultBodyLimit::max(PREVIEW_BODY_LIMIT));
    owner_routes(
        OpenApiRouter::new()
            .routes(routes!(
                handlers::list::list_sales,
                handlers::create::create_sale
            ))
            .routes(routes!(handlers::delete::delete_sale))
            .routes(routes!(handlers::duplicates::list_duplicate_sales))
            .routes(routes!(
                handlers::request_removal::request_duplicate_removal
            ))
            .routes(routes!(handlers::commit::import_sales))
            .merge(preview),
    )
}
