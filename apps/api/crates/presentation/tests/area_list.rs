#[path = "common/fixture.rs"]
mod fixture;

use axum::http::StatusCode;
use fixture::fixture;
use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_testkit::area_record;
use serde_json::{Value, json};

async fn list(query: &str) -> (StatusCode, Value) {
    let response = fixture(true).0.get(&format!("/api/areas{query}")).await;
    (response.status_code(), response.json::<Value>())
}

#[tokio::test]
async fn lists_thirty_areas_with_the_exact_summary_shape() {
    let (status, body) = list("?profile=coffee").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"].as_array().unwrap().len(), 30);
    assert_eq!(
        body["data"][0],
        json!({
            "id": 30,
            "name": "Area 30",
            "score": 58,
            "rank": 1,
            "scoreClass": 4,
            "verdict": "needs_field_check",
            "verdictLabel": "Perlu cek lapangan",
            "densityPerKm2": 32,
            "densityRank": 1,
            "areaKm2": 1.0,
            "counts": { "cafe": 30, "restaurant": 1, "snack": 1, "total": 32 }
        })
    );
    assert_eq!(body.as_object().unwrap().len(), 1);
}

#[tokio::test]
async fn ranks_run_from_one_to_thirty_with_six_areas_per_class() {
    let (_, body) = list("?profile=coffee").await;
    let rows = body["data"].as_array().unwrap();

    let ranks: Vec<u64> = rows
        .iter()
        .map(|row| row["rank"].as_u64().unwrap())
        .collect();
    assert_eq!(ranks, (1..=30).collect::<Vec<u64>>());
    for class in 0..=4u64 {
        let count = rows
            .iter()
            .filter(|row| row["scoreClass"].as_u64() == Some(class))
            .count();
        assert_eq!(count, 6, "class {class}");
    }
    assert_eq!(rows[29]["verdict"], "not_promising");
}

#[tokio::test]
async fn the_response_is_plain_json() {
    let response = fixture(true).0.get("/api/areas?profile=eatery").await;

    response.assert_status_ok();
    response.assert_header("content-type", "application/json");
}

#[tokio::test]
async fn both_profiles_are_served() {
    for profile in Profile::ALL {
        let (status, body) = list(&format!("?profile={}", profile.as_str())).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"].as_array().unwrap().len(), 30);
    }
}

#[tokio::test]
async fn a_profile_without_data_gives_an_empty_list_not_an_error() {
    let (server, (areas, ..)) = fixture(true);
    let _ = areas.with_records(Profile::Eatery, vec![]);

    let response = server.get("/api/areas?profile=eatery").await;

    response.assert_status_ok();
    assert_eq!(response.json::<Value>(), json!({ "data": [] }));
}

#[tokio::test]
async fn the_second_request_is_served_from_the_score_cache() {
    let (server, (areas, cache, ..)) = fixture(true);

    server
        .get("/api/areas?profile=coffee")
        .await
        .assert_status_ok();
    server
        .get("/api/areas?profile=coffee")
        .await
        .assert_status_ok();

    assert_eq!(areas.list_calls(), 1);
    assert_eq!(cache.put_calls(), 1);
}

#[tokio::test]
async fn a_dead_cache_still_serves_the_scores() {
    let (server, (_, cache, ..)) = fixture(true);
    cache.fail_gets_with(StorageError::Unavailable);
    cache.fail_puts_with(StorageError::Unavailable);

    let response = server.get("/api/areas?profile=coffee").await;

    response.assert_status_ok();
    assert_eq!(
        response.json::<Value>()["data"].as_array().unwrap().len(),
        30
    );
}

#[tokio::test]
async fn other_methods_are_not_allowed() {
    let server = fixture(true).0;

    for response in [
        server.post("/api/areas?profile=coffee").await,
        server.put("/api/areas?profile=coffee").await,
        server.patch("/api/areas?profile=coffee").await,
        server.delete("/api/areas?profile=coffee").await,
    ] {
        response.assert_status(StatusCode::METHOD_NOT_ALLOWED);
        response.assert_header("content-type", "application/problem+json");
    }
}

#[tokio::test]
async fn an_unavailable_store_is_a_503_that_leaks_nothing() {
    let (server, (areas, ..)) = fixture(true);
    areas.fail_next_with(StorageError::Unavailable);

    let response = server.get("/api/areas?profile=coffee").await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    let body = response.json::<Value>();
    assert_eq!(body["code"], "UNAVAILABLE");
    assert!(body.get("errors").is_none());
}

#[tokio::test]
async fn corrupt_stored_data_is_a_500_whose_text_never_reaches_the_client() {
    let (server, (areas, ..)) = fixture(true);
    areas.fail_next_with(StorageError::Corrupt(
        "SELECT * FROM area WHERE password = 'rahasia-sekali'".to_owned(),
    ));

    let response = server.get("/api/areas?profile=coffee").await;

    response.assert_status(StatusCode::INTERNAL_SERVER_ERROR);
    let text = response.text();
    assert!(!text.contains("SELECT") && !text.contains("rahasia-sekali"));
    assert_eq!(response.json::<Value>()["code"], "INTERNAL_ERROR");
}

#[tokio::test]
async fn corrupt_scores_such_as_more_than_thirty_areas_are_a_500() {
    let (server, (areas, ..)) = fixture(true);
    let too_many = (0..31)
        .map(|id| area_record(id, &format!("A{id}"), [500_000; 6]))
        .collect();
    let areas = areas.with_records(Profile::Coffee, too_many);

    let response = server.get("/api/areas?profile=coffee").await;

    assert_eq!(areas.list_calls(), 1);
    response.assert_status(StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn the_store_recovers_after_a_failure() {
    let (server, (areas, ..)) = fixture(true);
    areas.fail_next_with(StorageError::Unavailable);

    server
        .get("/api/areas?profile=coffee")
        .await
        .assert_status(StatusCode::SERVICE_UNAVAILABLE);
    server
        .get("/api/areas?profile=coffee")
        .await
        .assert_status_ok();
}
