use std::any::Any;
use std::time::Duration;

use axum::{
    Router,
    error_handling::HandleErrorLayer,
    extract::DefaultBodyLimit,
    middleware::{from_fn, from_fn_with_state},
};
use tower::ServiceBuilder;
use tower_http::{
    catch_panic::CatchPanicLayer,
    compression::CompressionLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::Level;

use crate::middleware::{LoadShedder, discard_unusable_request_id, shed_load};
use crate::problem::{
    fallbacks::{panicked, timed_out},
    request_id,
};
use crate::request_span::{REQUEST_ID_HEADER, request_span};

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_BODY_BYTES: usize = 1024 * 1024;

pub fn apply(router: Router, max_in_flight: usize) -> Router {
    router
        .layer(CompressionLayer::new())
        .layer(CatchPanicLayer::custom(|payload: Box<dyn Any + Send>| {
            panicked(payload.as_ref())
        }))
        .layer(
            ServiceBuilder::new()
                .layer(HandleErrorLayer::new(timed_out))
                .timeout(REQUEST_TIMEOUT),
        )
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(from_fn_with_state(
            LoadShedder::new(max_in_flight),
            shed_load,
        ))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(request_span)
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .layer(from_fn(request_id::scope))
        .layer(PropagateRequestIdLayer::new(REQUEST_ID_HEADER))
        .layer(SetRequestIdLayer::new(REQUEST_ID_HEADER, MakeRequestUuid))
        .layer(from_fn(discard_unusable_request_id))
}
