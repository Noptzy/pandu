use axum::{body::to_bytes, http::StatusCode, response::IntoResponse};
use pandu_presentation::problem::{ApiError, FieldIssue};
use serde_json::Value;

async fn render(error: ApiError) -> (StatusCode, Value) {
    let response = error.into_response();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

fn issue(code: &str) -> FieldIssue {
    FieldIssue::new("query.profile", code, format!("alasan {code}"))
}

#[test]
fn unavailable_and_timed_out_ask_the_client_to_retry_later() {
    for error in [ApiError::Unavailable, ApiError::TimedOut] {
        let response = error.into_response();

        assert_eq!(response.headers()["retry-after"], "5");
    }
}

#[test]
fn only_waiting_and_unavailable_errors_carry_retry_after() {
    for error in [
        ApiError::Internal,
        ApiError::Forbidden,
        ApiError::RouteNotFound,
        ApiError::MalformedBody,
        ApiError::invalid(issue("A")),
    ] {
        assert!(error.into_response().headers().get("retry-after").is_none());
    }
}

#[test]
fn every_server_error_is_marked_no_store_and_client_errors_are_not() {
    for error in [
        ApiError::Unavailable,
        ApiError::TimedOut,
        ApiError::Internal,
    ] {
        assert_eq!(error.into_response().headers()["cache-control"], "no-store");
    }
    for error in [ApiError::Forbidden, ApiError::AreaNotFound(1)] {
        assert!(
            error
                .into_response()
                .headers()
                .get("cache-control")
                .is_none()
        );
    }
}

#[tokio::test]
async fn a_timeout_has_its_own_friendly_detail() {
    let (status, body) = render(ApiError::TimedOut).await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["code"], "UNAVAILABLE");
    assert_eq!(
        body["detail"],
        "Permintaan memakan waktu terlalu lama. Coba lagi sebentar lagi."
    );
}
