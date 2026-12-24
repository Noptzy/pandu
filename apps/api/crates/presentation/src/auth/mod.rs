pub mod cookie;
pub mod dto;
mod examples;
mod handlers;
mod signed_in_response;

use axum::middleware::{from_fn, map_response};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::middleware::{no_store, require_owner};
use crate::state::AppState;

pub fn routes() -> OpenApiRouter<AppState> {
    let owned = OpenApiRouter::new()
        .routes(routes!(handlers::activity::record_activity))
        .routes(routes!(handlers::me::me))
        .route_layer(from_fn(require_owner));
    OpenApiRouter::new()
        .routes(routes!(handlers::register::register))
        .routes(routes!(handlers::login::login))
        .routes(routes!(handlers::logout::logout))
        .routes(routes!(handlers::forgot_password::forgot_password))
        .routes(routes!(handlers::reset_password::reset_password))
        .merge(owned)
        .layer(map_response(no_store))
}
