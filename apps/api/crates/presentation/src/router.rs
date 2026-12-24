use std::sync::Arc;

use axum::{Extension, Json, Router, middleware::from_fn_with_state, routing::get};
use utoipa::openapi::OpenApi as OpenApiDocument;
use utoipa_scalar::{Scalar, Servable};

use crate::{
    api_routes::api_routes,
    layers,
    middleware::{MAX_IN_FLIGHT, Replays, Sessions, mutation_guard},
    problem::fallbacks::{method_not_allowed, route_not_found},
    state::AppState,
};

pub fn build_router(state: AppState) -> Router {
    let (routes, document) = api_routes();

    let api = if state.expose_docs {
        with_docs(routes, document)
    } else {
        routes
    };

    let api = api
        .layer(Extension(Replays(Arc::clone(&state.idempotency))))
        .layer(Extension(Sessions(Arc::clone(&state.auth))))
        .layer(from_fn_with_state(state.clone(), mutation_guard))
        .fallback(route_not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .with_state(state);

    layers::apply(
        Router::new().nest("/api", api).fallback(route_not_found),
        MAX_IN_FLIGHT,
    )
}

fn with_docs(routes: Router<AppState>, document: OpenApiDocument) -> Router<AppState> {
    let served_document = document.clone();
    routes
        .route(
            "/openapi.json",
            get(move || {
                let document = served_document.clone();
                async move { Json(document) }
            }),
        )
        .merge(Scalar::with_url("/docs", document))
}
