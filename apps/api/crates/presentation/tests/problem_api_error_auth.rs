use std::time::Duration;

use axum::{
    body::to_bytes,
    http::{StatusCode, header::CONTENT_TYPE, header::RETRY_AFTER},
    response::IntoResponse,
};
use pandu_presentation::problem::{ApiError, ErrorCode, FieldIssue};
use serde_json::Value;

async fn render(error: ApiError) -> (StatusCode, Option<String>, Value) {
    let response = error.into_response();
    let status = response.status();
    let retry_after = response
        .headers()
        .get(RETRY_AFTER)
        .map(|value| value.to_str().unwrap().to_owned());
    assert_eq!(response.headers()[CONTENT_TYPE], "application/problem+json");
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, retry_after, serde_json::from_slice(&bytes).unwrap())
}

fn taken() -> FieldIssue {
    FieldIssue::new("body.email", "EMAIL_TAKEN", "Email ini sudah terdaftar.")
}

#[test]
fn every_new_variant_has_one_status_and_one_code() {
    let table = [
        (ApiError::Unauthenticated, 401, ErrorCode::Unauthorized),
        (ApiError::InvalidCredentials, 401, ErrorCode::Unauthorized),
        (ApiError::Forbidden, 403, ErrorCode::Forbidden),
        (ApiError::BusinessNotFound, 404, ErrorCode::NotFound),
        (ApiError::UnsupportedMediaType, 415, ErrorCode::BadRequest),
        (ApiError::MalformedBody, 400, ErrorCode::BadRequest),
        (ApiError::PayloadTooLarge, 413, ErrorCode::BadRequest),
        (ApiError::Conflict(taken()), 409, ErrorCode::Conflict),
        (
            ApiError::RateLimited(Duration::from_secs(5)),
            429,
            ErrorCode::TooManyRequests,
        ),
    ];

    for (error, status, code) in table {
        assert_eq!(
            error.status_and_code(),
            (StatusCode::from_u16(status).unwrap(), code)
        );
    }
}

#[tokio::test]
async fn the_error_codes_are_the_screaming_snake_strings_the_web_maps() {
    for (error, code) in [
        (ApiError::Unauthenticated, "UNAUTHORIZED"),
        (ApiError::Forbidden, "FORBIDDEN"),
        (ApiError::Conflict(taken()), "CONFLICT"),
        (
            ApiError::RateLimited(Duration::from_secs(1)),
            "TOO_MANY_REQUESTS",
        ),
    ] {
        assert_eq!(render(error).await.2["code"], code);
    }
}

#[tokio::test]
async fn a_conflict_lists_its_field_and_uses_its_text_as_the_detail() {
    let (status, _, body) = render(ApiError::Conflict(taken())).await;

    assert_eq!(status, 409);
    assert_eq!(body["errors"][0]["code"], "EMAIL_TAKEN");
    assert_eq!(body["detail"], "Email ini sudah terdaftar.");
}

#[tokio::test]
async fn rate_limits_set_retry_after_rounded_up_and_never_below_one() {
    for (wait, header, text) in [
        (Duration::from_millis(1), "1", "1 detik"),
        (Duration::from_secs(2), "2", "2 detik"),
        (Duration::from_millis(59_001), "60", "60 detik"),
        (Duration::from_secs(61), "61", "2 menit"),
        (Duration::from_mins(15), "900", "15 menit"),
        (Duration::ZERO, "1", "1 detik"),
    ] {
        let (status, retry_after, body) = render(ApiError::RateLimited(wait)).await;

        assert_eq!(status, 429);
        assert_eq!(retry_after.as_deref(), Some(header), "{wait:?}");
        assert!(body["detail"].as_str().unwrap().contains(text), "{wait:?}");
    }
}

#[tokio::test]
async fn only_rate_limits_carry_retry_after() {
    for error in [
        ApiError::Unauthenticated,
        ApiError::Forbidden,
        ApiError::MalformedBody,
        ApiError::Internal,
    ] {
        assert_eq!(render(error).await.1, None);
    }
}

#[tokio::test]
async fn credential_and_session_failures_use_different_plain_texts() {
    let wrong = render(ApiError::InvalidCredentials).await.2["detail"].clone();
    let expired = render(ApiError::Unauthenticated).await.2["detail"].clone();

    assert_ne!(wrong, expired);
    assert!(
        wrong
            .as_str()
            .unwrap()
            .contains("Email atau kata sandi salah")
    );
    assert!(expired.as_str().unwrap().contains("sesi sudah berakhir"));
}

#[tokio::test]
async fn nothing_technical_appears_in_any_new_problem() {
    for error in [
        ApiError::Unauthenticated,
        ApiError::InvalidCredentials,
        ApiError::Forbidden,
        ApiError::BusinessNotFound,
        ApiError::UnsupportedMediaType,
        ApiError::MalformedBody,
        ApiError::PayloadTooLarge,
    ] {
        let text = render(error).await.2.to_string();

        for word in [
            "Origin",
            "Content-Type",
            "JSON",
            "cookie",
            "token",
            "SQL",
            "Valkey",
        ] {
            assert!(!text.contains(word), "{word} in {text}");
        }
    }
}
