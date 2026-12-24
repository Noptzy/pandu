use axum::{
    extract::{Request, State},
    http::{HeaderMap, Method, header::CONTENT_TYPE, header::ORIGIN},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::problem::ApiError;
use crate::state::AppState;

const JSON_MEDIA_TYPE: &str = "application/json";

#[must_use]
pub fn changes_nothing(method: &Method) -> bool {
    matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS)
}

fn comes_from(headers: &HeaderMap, public_origin: &str) -> bool {
    headers
        .get(ORIGIN)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|origin| origin == public_origin)
}

fn sends_json(headers: &HeaderMap) -> bool {
    headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|media_type| media_type.trim().eq_ignore_ascii_case(JSON_MEDIA_TYPE))
}

pub async fn mutation_guard(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    if changes_nothing(request.method()) {
        return next.run(request).await;
    }
    if !comes_from(request.headers(), &state.public_origin) {
        return ApiError::Forbidden.into_response();
    }
    if !sends_json(request.headers()) {
        return ApiError::UnsupportedMediaType.into_response();
    }
    next.run(request).await
}
