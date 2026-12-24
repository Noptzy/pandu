use axum::extract::{
    path::ErrorKind,
    rejection::{BytesRejection, JsonRejection, PathRejection, QueryRejection},
};

use super::api_error::ApiError;
use super::details::FieldIssue;

impl From<QueryRejection> for ApiError {
    fn from(_: QueryRejection) -> Self {
        Self::invalid(FieldIssue::new(
            "query",
            "INVALID_QUERY",
            "Isian di alamat tidak terbaca. Periksa kembali lalu coba lagi.",
        ))
    }
}

fn invalid_path() -> ApiError {
    ApiError::invalid(FieldIssue::new(
        "path",
        "INVALID_PATH",
        "Nomor atau nama di alamat tidak benar. Periksa kembali alamat yang dipakai.",
    ))
}

impl From<PathRejection> for ApiError {
    fn from(rejection: PathRejection) -> Self {
        match &rejection {
            PathRejection::FailedToDeserializePathParams(failure)
                if !matches!(
                    failure.kind(),
                    ErrorKind::WrongNumberOfParameters { .. } | ErrorKind::UnsupportedType { .. }
                ) =>
            {
                invalid_path()
            }
            other => {
                tracing::error!(rejection = %other, "path parameters could not be read");
                Self::Internal
            }
        }
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        match rejection {
            JsonRejection::MissingJsonContentType(_) => Self::UnsupportedMediaType,
            JsonRejection::JsonSyntaxError(_) => Self::MalformedBody,
            JsonRejection::JsonDataError(_) => Self::invalid(FieldIssue::new(
                "body",
                "INVALID_BODY",
                "Ada isian yang kurang atau salah bentuk. Periksa kembali lalu coba lagi.",
            )),
            JsonRejection::BytesRejection(BytesRejection::FailedToBufferBody(_)) => {
                Self::PayloadTooLarge
            }
            other => {
                tracing::error!(rejection = %other, "request body could not be read");
                Self::Internal
            }
        }
    }
}
