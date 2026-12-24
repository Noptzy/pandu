#[path = "common/fixture.rs"]
mod fixture;

use axum::http::StatusCode;
use fixture::fixture;
use serde_json::Value;

async fn list(query: &str) -> (StatusCode, Value) {
    let response = fixture(true).0.get(&format!("/api/areas{query}")).await;
    (response.status_code(), response.json::<Value>())
}

#[tokio::test]
async fn a_missing_profile_is_a_validation_problem_on_query_profile() {
    let (status, body) = list("").await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "VALIDATION_FAILED");
    assert_eq!(body["errors"][0]["location"], "query.profile");
    assert_eq!(body["errors"][0]["code"], "REQUIRED");
}

#[tokio::test]
async fn unknown_profiles_are_rejected_with_a_friendly_indonesian_reason() {
    for query in [
        "?profile=tea",
        "?profile=",
        "?profile=COFFEE",
        "?profile=Coffee",
        "?profile=%20coffee",
        "?profile=coffee%20",
        "?profile=kopi",
        "?profile=%E2%98%95",
        "?profile=%F0%9F%98%80",
    ] {
        let (status, body) = list(query).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{query}");
        assert_eq!(body["errors"][0]["code"], "UNKNOWN_PROFILE", "{query}");
        assert_eq!(body["errors"][0]["location"], "query.profile", "{query}");
        assert_eq!(
            body["detail"], "Jenis usaha tidak dikenal. Pilih coffee atau eatery.",
            "{query}"
        );
    }
}

#[tokio::test]
async fn a_very_long_profile_value_is_rejected_not_echoed() {
    let long = "x".repeat(5_000);
    let (status, body) = list(&format!("?profile={long}")).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!body.to_string().contains("xxxxx"));
}

#[tokio::test]
async fn a_repeated_profile_parameter_is_a_validation_problem() {
    let (status, body) = list("?profile=coffee&profile=eatery").await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["errors"][0]["code"], "INVALID_QUERY");
}

#[tokio::test]
async fn an_unknown_parameter_is_a_validation_problem_instead_of_being_ignored() {
    for url in [
        "/api/areas?profile=coffee&sort=name",
        "/api/areas/1?profile=coffee&profil=eatery",
        "/api/areas/compare?ids=1,2&profile=coffee&extra=1",
    ] {
        let response = fixture(true).0.get(url).await;

        response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            response.json::<Value>()["errors"][0]["code"],
            "INVALID_QUERY",
            "{url}"
        );
    }
}
