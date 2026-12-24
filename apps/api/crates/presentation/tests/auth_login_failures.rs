use std::time::Duration;

use axum::http::StatusCode;
use pandu_domain::StorageError;
use pandu_domain::ports::HashError;
use pandu_testkit::auth_server::{ORIGIN, OWNER_EMAIL, PASSWORD, auth_fixture};
use serde_json::{Value, json};

fn credentials(email: &str, password: &str) -> Value {
    json!({"email": email, "password": password})
}

#[tokio::test]
async fn the_fifth_failure_locks_the_account_and_the_sixth_attempt_is_a_429_with_retry_after() {
    let fixture = auth_fixture();
    for _ in 0..5 {
        fixture
            .server
            .post("/api/auth/login")
            .add_header("origin", ORIGIN)
            .json(&credentials(OWNER_EMAIL, "salah-salah-salah"))
            .await
            .assert_status(StatusCode::UNAUTHORIZED);
    }

    let response = fixture
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&credentials(OWNER_EMAIL, PASSWORD))
        .await;

    response.assert_status(StatusCode::TOO_MANY_REQUESTS);
    response.assert_header("retry-after", "60");
    let json = response.json::<Value>();
    assert_eq!(json["code"], "TOO_MANY_REQUESTS");
    assert_eq!(
        json["detail"],
        "Terlalu banyak percobaan. Coba lagi dalam 60 detik."
    );
}

#[tokio::test]
async fn retry_after_rounds_up_and_the_text_switches_to_minutes() {
    let fixture = auth_fixture();
    fixture
        .ports
        .limiter
        .force_block("login-ip", Duration::from_millis(90_500));

    let response = fixture
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&credentials(OWNER_EMAIL, PASSWORD))
        .await;

    response.assert_status(StatusCode::TOO_MANY_REQUESTS);
    response.assert_header("retry-after", "91");
    assert_eq!(
        response.json::<Value>()["detail"],
        "Terlalu banyak percobaan. Coba lagi dalam 2 menit."
    );
}

#[tokio::test]
async fn busy_hashing_slots_answer_429_with_retry_after_two() {
    let fixture = auth_fixture();
    fixture.ports.hasher.fail_with(HashError::Saturated);

    let response = fixture
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&credentials(OWNER_EMAIL, PASSWORD))
        .await;

    response.assert_status(StatusCode::TOO_MANY_REQUESTS);
    response.assert_header("retry-after", "2");
}

#[tokio::test]
async fn a_proxy_header_without_a_trusted_peer_never_changes_the_limit_address() {
    let fixture = auth_fixture();
    for header in ["203.0.113.9", "bukan-ip", "203.0.113.9, 10.0.0.1"] {
        let _ = fixture
            .server
            .post("/api/auth/login")
            .add_header("origin", ORIGIN)
            .add_header("x-real-ip", header)
            .json(&credentials(OWNER_EMAIL, PASSWORD))
            .await;
    }

    assert_eq!(fixture.ports.limiter.hits("login-ip", "203.0.113.9"), 0);
    assert_eq!(fixture.ports.limiter.hits("login-ip", "unknown"), 3);
}

#[tokio::test]
async fn blank_fields_and_a_malformed_email_are_422_with_codes() {
    let fixture = auth_fixture();

    let response = fixture
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&credentials("bukan-email", ""))
        .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    let codes: Vec<String> = response.json::<Value>()["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| issue["code"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(codes, ["EMAIL_INVALID", "PASSWORD_REQUIRED"]);
}

#[tokio::test]
async fn store_failures_answer_with_generic_problems_and_never_their_text() {
    for (failure, status) in [
        (StorageError::Unavailable, StatusCode::SERVICE_UNAVAILABLE),
        (
            StorageError::Corrupt("rahasia-driver-xyz".to_owned()),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    ] {
        let fixture = auth_fixture();
        fixture.ports.limiter.fail_with(failure);

        let response = fixture
            .server
            .post("/api/auth/login")
            .add_header("origin", ORIGIN)
            .json(&credentials(OWNER_EMAIL, PASSWORD))
            .await;

        response.assert_status(status);
        assert!(!response.text().contains("rahasia"));
        assert!(!response.text().contains("Corrupt"));
        assert_eq!(
            response.json::<Value>().as_object().unwrap().get("errors"),
            None
        );
    }
}
