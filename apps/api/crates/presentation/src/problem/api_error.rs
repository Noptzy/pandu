use std::time::Duration;

use axum::{
    body::Body,
    http::{
        HeaderValue, StatusCode,
        header::{CACHE_CONTROL, CONTENT_TYPE, RETRY_AFTER},
    },
    response::{IntoResponse, Response},
};

use super::details::{
    ErrorCode, FieldIssue, PROBLEM_CONTENT_TYPE, PROBLEM_TYPE_BLANK, ProblemDetails,
};
use super::request_id;

pub const UNAVAILABLE_RETRY_SECONDS: u64 = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    Invalid(Vec<FieldIssue>),
    Unauthenticated,
    InvalidCredentials,
    Forbidden,
    AreaNotFound(i16),
    BusinessNotFound,
    MenuItemNotFound,
    SaleNotFound,
    Missing(&'static str),
    RouteNotFound,
    MethodNotAllowed,
    UnsupportedMediaType,
    MalformedBody,
    PayloadTooLarge,
    Conflict(FieldIssue),
    RateLimited(Duration),
    Unavailable,
    TimedOut,
    Internal,
}

impl ApiError {
    #[must_use]
    pub fn invalid(issue: FieldIssue) -> Self {
        Self::Invalid(vec![issue])
    }

    #[must_use]
    pub const fn status_and_code(&self) -> (StatusCode, ErrorCode) {
        match self {
            Self::Invalid(_) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                ErrorCode::ValidationFailed,
            ),
            Self::Unauthenticated | Self::InvalidCredentials => {
                (StatusCode::UNAUTHORIZED, ErrorCode::Unauthorized)
            }
            Self::Forbidden => (StatusCode::FORBIDDEN, ErrorCode::Forbidden),
            Self::AreaNotFound(_)
            | Self::BusinessNotFound
            | Self::MenuItemNotFound
            | Self::SaleNotFound
            | Self::Missing(_)
            | Self::RouteNotFound => (StatusCode::NOT_FOUND, ErrorCode::NotFound),
            Self::MethodNotAllowed => (StatusCode::METHOD_NOT_ALLOWED, ErrorCode::BadRequest),
            Self::UnsupportedMediaType => {
                (StatusCode::UNSUPPORTED_MEDIA_TYPE, ErrorCode::BadRequest)
            }
            Self::MalformedBody => (StatusCode::BAD_REQUEST, ErrorCode::BadRequest),
            Self::PayloadTooLarge => (StatusCode::PAYLOAD_TOO_LARGE, ErrorCode::BadRequest),
            Self::Conflict(_) => (StatusCode::CONFLICT, ErrorCode::Conflict),
            Self::RateLimited(_) => (StatusCode::TOO_MANY_REQUESTS, ErrorCode::TooManyRequests),
            Self::Unavailable | Self::TimedOut => {
                (StatusCode::SERVICE_UNAVAILABLE, ErrorCode::Unavailable)
            }
            Self::Internal => (StatusCode::INTERNAL_SERVER_ERROR, ErrorCode::InternalError),
        }
    }

    fn into_problem(self) -> ProblemDetails {
        let (status, code) = self.status_and_code();
        let detail = self.detail();
        ProblemDetails {
            problem_type: PROBLEM_TYPE_BLANK,
            title: status.canonical_reason().unwrap_or_default().to_owned(),
            status: status.as_u16(),
            detail,
            code,
            request_id: request_id::current(),
            errors: match self {
                Self::Invalid(issues) => issues,
                Self::Conflict(issue) => vec![issue],
                _ => Vec::new(),
            },
        }
    }

    fn retry_after_seconds(&self) -> Option<u64> {
        match self {
            Self::RateLimited(wait) => Some(wait.as_secs() + u64::from(wait.subsec_nanos() > 0)),
            Self::Unavailable | Self::TimedOut => Some(UNAVAILABLE_RETRY_SECONDS),
            _ => None,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, _) = self.status_and_code();
        let retry_after = self.retry_after_seconds();
        let body = serde_json::to_vec(&self.into_problem()).unwrap_or_default();
        let mut response = Response::new(Body::from(body));
        *response.status_mut() = status;
        let headers = response.headers_mut();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static(PROBLEM_CONTENT_TYPE));
        if status.is_server_error() {
            headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
        }
        if let Some(seconds) = retry_after {
            headers.insert(RETRY_AFTER, HeaderValue::from(seconds.max(1)));
        }
        response
    }
}
