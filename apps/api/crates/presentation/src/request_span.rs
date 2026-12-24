use axum::{body::Body, http::HeaderName, http::Request};
use tracing::{Span, info_span};

pub const REQUEST_ID_HEADER: HeaderName = HeaderName::from_static("x-request-id");

pub fn request_span(request: &Request<Body>) -> Span {
    let request_id = request
        .headers()
        .get(REQUEST_ID_HEADER)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    info_span!(
        "http_request",
        method = %request.method(),
        path = request.uri().path(),
        request_id,
    )
}
