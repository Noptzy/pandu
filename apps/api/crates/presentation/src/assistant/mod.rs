pub mod dto;
mod examples;
mod handlers;
mod stream;

use axum::middleware::map_response;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::middleware::no_store;
use crate::owner_routes::owner_routes;
use crate::state::AppState;

pub use stream::ChannelSink;

pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::send_message::send_assistant_message))
        .layer(map_response(no_store))
        .merge(owner_routes(
            OpenApiRouter::new()
                .routes(routes!(handlers::list_conversations::list_conversations))
                .routes(routes!(handlers::read_conversation::read_conversation)),
        ))
}
