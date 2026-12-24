#[path = "common/fixture.rs"]
mod fixture;

use axum::http::StatusCode;
use fixture::fixture;
use serde_json::Value;

async fn get(path_and_query: &str) -> (StatusCode, Value) {
    let response = fixture(true)
        .0
        .get(&format!("/api/areas/{path_and_query}"))
        .await;
    (response.status_code(), response.json::<Value>())
}

#[tokio::test]
async fn ids_outside_the_valid_range_are_a_422_not_a_404() {
    for id in [
        "-1",
        "-32768",
        "-32769",
        "32768",
        "65536",
        "4294967296",
        "9223372036854775808",
        "170141183460469231731687303715884105728",
        "999999999999999999999999999999999999999999999999",
        "-999999999999999999999999999999999999999999999999",
    ] {
        let (status, body) = get(&format!("{id}?profile=coffee")).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{id}");
        assert_eq!(body["errors"][0]["location"], "path.id", "{id}");
        assert_eq!(body["errors"][0]["code"], "ID_OUT_OF_RANGE", "{id}");
    }
}

#[tokio::test]
async fn ids_that_are_not_whole_numbers_are_a_422() {
    for id in [
        "abc",
        "1.5",
        "1e2",
        "0x10",
        "%20",
        "--1",
        "1%2C2",
        "%D9%A3",
        "%E2%98%95",
        "null",
        "undefined",
        "NaN",
    ] {
        let (status, body) = get(&format!("{id}?profile=coffee")).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{id}");
        assert_eq!(body["errors"][0]["code"], "INVALID_ID", "{id}");
        assert_eq!(
            body["detail"], "Nomor area harus berupa angka bulat, misalnya 4.",
            "{id}"
        );
    }
}

#[tokio::test]
async fn bytes_that_are_not_text_are_a_422_too() {
    let (status, body) = get("%FF?profile=coffee").await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "VALIDATION_FAILED");
}

#[tokio::test]
async fn a_missing_or_unknown_profile_is_a_422() {
    let (status, body) = get("10").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["errors"][0]["code"], "REQUIRED");

    let (status, body) = get("10?profile=tea").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["errors"][0]["code"], "UNKNOWN_PROFILE");
}

#[tokio::test]
async fn a_bad_id_is_reported_before_a_bad_profile() {
    let (status, body) = get("abc?profile=tea").await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["errors"][0]["location"], "path.id");
}
