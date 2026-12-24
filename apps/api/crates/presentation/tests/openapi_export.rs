#[path = "common/fixture.rs"]
mod fixture;

use fixture::fixture;
use pandu_presentation::openapi_json;
use serde_json::Value;

async fn document() -> Value {
    let response = fixture(true).0.get("/api/openapi.json").await;
    response.assert_status_ok();
    response.json::<Value>()
}

fn generated() -> Value {
    serde_json::from_str(&openapi_json().expect("renders")).expect("is JSON")
}

#[test]
fn the_generated_text_is_valid_json_with_all_paths() {
    let document = generated();

    let paths: Vec<&str> = document["paths"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        paths,
        [
            "/approvals",
            "/approvals/{id}/approve",
            "/approvals/{id}/reject",
            "/areas",
            "/areas/compare",
            "/areas/{id}",
            "/assistant/conversations",
            "/assistant/conversations/{id}",
            "/assistant/messages",
            "/auth/activity",
            "/auth/forgot-password",
            "/auth/login",
            "/auth/logout",
            "/auth/me",
            "/auth/register",
            "/auth/reset-password",
            "/business",
            "/health",
            "/map/areas",
            "/map/points",
            "/menu",
            "/menu/{id}",
            "/production/plan",
            "/production/priority",
            "/production/weights",
            "/readyz",
            "/sales",
            "/sales/duplicates",
            "/sales/duplicates/removal-request",
            "/sales/import",
            "/sales/import/preview",
            "/sales/{id}",
            "/watchlist",
            "/watchlist/{id}"
        ]
    );
}

#[test]
fn generating_twice_gives_byte_identical_text() {
    assert_eq!(openapi_json().unwrap(), openapi_json().unwrap());
}

#[tokio::test]
async fn the_generated_text_matches_the_served_document() {
    assert_eq!(generated(), document().await);
}

#[test]
fn the_generated_text_needs_no_data_store_and_ends_in_a_complete_object() {
    let text = openapi_json().unwrap();

    assert!(text.trim_start().starts_with('{') && text.trim_end().ends_with('}'));
}
