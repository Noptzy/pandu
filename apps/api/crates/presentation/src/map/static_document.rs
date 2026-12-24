use std::hash::{DefaultHasher, Hasher};

use axum::{
    body::{Body, Bytes},
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH},
    },
    response::Response,
};
use serde::Serialize;

use crate::problem::ApiError;

pub const GEOJSON_CONTENT_TYPE: &str = "application/geo+json";
pub const CACHE_CONTROL_VALUE: &str = "public, max-age=86400, must-revalidate";
const WEAK_PREFIX: &str = "W/";
const ANY_TAG: &str = "*";

#[derive(Debug, Clone)]
pub struct StaticDocument {
    body: Bytes,
    etag: HeaderValue,
}

fn entity_tag(body: &[u8]) -> String {
    let mut hasher = DefaultHasher::new();
    hasher.write(body);
    format!("\"{:x}-{:016x}\"", body.len(), hasher.finish())
}

fn lists_tag(header: &str, etag: &str) -> bool {
    header.split(',').map(str::trim).any(|candidate| {
        candidate == ANY_TAG || candidate.strip_prefix(WEAK_PREFIX).unwrap_or(candidate) == etag
    })
}

fn internal(error: &impl std::fmt::Display) -> ApiError {
    tracing::error!(%error, "static document could not be built");
    ApiError::Internal
}

impl StaticDocument {
    pub fn json(value: &impl Serialize) -> Result<Self, ApiError> {
        let body = serde_json::to_vec(value).map_err(|error| internal(&error))?;
        let etag = HeaderValue::from_str(&entity_tag(&body)).map_err(|error| internal(&error))?;
        Ok(Self {
            body: Bytes::from(body),
            etag,
        })
    }

    #[must_use]
    pub fn respond(&self, request_headers: &HeaderMap) -> Response {
        let unchanged = request_headers
            .get_all(IF_NONE_MATCH)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .any(|header| lists_tag(header, self.etag.to_str().unwrap_or_default()));
        let mut response = if unchanged {
            let mut response = Response::new(Body::empty());
            *response.status_mut() = StatusCode::NOT_MODIFIED;
            response
        } else {
            let mut response = Response::new(Body::from(self.body.clone()));
            response
                .headers_mut()
                .insert(CONTENT_TYPE, HeaderValue::from_static(GEOJSON_CONTENT_TYPE));
            response
        };
        let headers = response.headers_mut();
        headers.insert(ETAG, self.etag.clone());
        headers.insert(CACHE_CONTROL, HeaderValue::from_static(CACHE_CONTROL_VALUE));
        response
    }
}
