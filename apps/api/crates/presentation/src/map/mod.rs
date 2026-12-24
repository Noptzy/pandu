pub mod document_slot;
pub mod documents;
pub mod dto;
mod examples;
mod handlers;
pub mod static_document;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

pub use documents::MapDocuments;

pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::points::get_map_points))
        .routes(routes!(handlers::areas::get_map_areas))
}
