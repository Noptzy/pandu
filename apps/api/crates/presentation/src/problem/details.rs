use serde::Serialize;
use utoipa::ToSchema;

pub const PROBLEM_CONTENT_TYPE: &str = "application/problem+json";
pub const PROBLEM_TYPE_BLANK: &str = "about:blank";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    Unauthorized,
    Forbidden,
    NotFound,
    BadRequest,
    ValidationFailed,
    Conflict,
    TooManyRequests,
    Unavailable,
    InternalError,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct FieldIssue {
    #[schema(example = "query.profile")]
    pub location: String,
    #[schema(example = "UNKNOWN_PROFILE")]
    pub code: String,
    #[schema(example = "Jenis usaha tidak dikenal. Pilih coffee atau eatery.")]
    pub detail: String,
}

impl FieldIssue {
    #[must_use]
    pub fn new(location: &str, code: &str, detail: impl Into<String>) -> Self {
        Self {
            location: location.to_owned(),
            code: code.to_owned(),
            detail: detail.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProblemDetails {
    #[serde(rename = "type")]
    #[schema(example = "about:blank")]
    pub problem_type: &'static str,
    #[schema(example = "Unprocessable Entity")]
    pub title: String,
    #[schema(example = 422)]
    pub status: u16,
    #[schema(example = "Jenis usaha tidak dikenal. Pilih coffee atau eatery.")]
    pub detail: String,
    pub code: ErrorCode,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21")]
    pub request_id: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<FieldIssue>,
}
