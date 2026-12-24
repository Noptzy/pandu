mod check;
mod dto;
mod ready;

use axum::middleware::map_response;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::middleware::no_store;
use crate::state::AppState;

pub use ready::READINESS_TIMEOUT;

pub fn routes() -> OpenApiRouter<AppState> {
    let readiness = OpenApiRouter::new()
        .routes(routes!(ready::ready))
        .layer(map_response(no_store));
    OpenApiRouter::new()
        .routes(routes!(check::check))
        .merge(readiness)
}
