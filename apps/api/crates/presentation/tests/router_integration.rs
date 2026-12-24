#![cfg(feature = "integration")]

#[path = "common/real_stack.rs"]
mod real_stack;

use axum::http::{HeaderValue, StatusCode};
use real_stack::real_stack;
use serde_json::Value;

const KIARACONDONG: u64 = 15;

fn count_layer(document: &Value, layer: &str) -> usize {
    document["features"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|feature| feature["properties"]["layer"] == layer)
        .count()
}

#[tokio::test]
async fn the_real_coffee_ranking_puts_kiaracondong_first_among_thirty() {
    let stack = real_stack().await;

    let body = stack
        .server
        .get("/api/areas?profile=coffee")
        .await
        .json::<Value>();

    let rows = body["data"].as_array().unwrap();
    assert_eq!(rows.len(), 30);
    assert_eq!(rows[0]["name"], "Kiaracondong");
    assert_eq!(rows[0]["rank"], 1);
    assert_eq!(rows[0]["id"], KIARACONDONG);
    let ranks: Vec<u64> = rows
        .iter()
        .map(|row| row["rank"].as_u64().unwrap())
        .collect();
    assert_eq!(ranks, (1..=30).collect::<Vec<u64>>());
}

#[tokio::test]
async fn the_real_detail_adds_its_contributions_up_to_the_score() {
    let stack = real_stack().await;

    let body = stack
        .server
        .get(&format!("/api/areas/{KIARACONDONG}?profile=coffee"))
        .await
        .json::<Value>();

    let data = &body["data"];
    let total: f64 = data["factors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|factor| factor["contribution"].as_f64().unwrap())
        .sum();
    assert!((total - data["score"].as_f64().unwrap()).abs() <= 0.5);
    assert_eq!(data["factors"].as_array().unwrap().len(), 6);
    assert_ne!(data["reasons"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn the_real_comparison_matches_the_prototype_sentence() {
    let stack = real_stack().await;

    let body = stack
        .server
        .get("/api/areas/compare?ids=1,12,6&profile=coffee")
        .await
        .json::<Value>();

    assert_eq!(
        body["data"]["summary"],
        "Coblong unggul dengan skor 54. Paling kuat di penarik keramaian (100), paling lemah di persaingan (10)."
    );
}

#[tokio::test]
async fn the_real_map_points_hold_5775_food_points_and_2161_crowd_pullers() {
    let stack = real_stack().await;

    let response = stack.server.get("/api/map/points").await;

    response.assert_status_ok();
    response.assert_header("cache-control", "public, max-age=86400, must-revalidate");
    let document = response.json::<Value>();
    assert_eq!(count_layer(&document, "fnb"), 5_775);
    assert_eq!(count_layer(&document, "crowd_puller"), 2_161);
    assert_eq!(document["features"].as_array().unwrap().len(), 7_936);
}

#[tokio::test]
async fn the_real_map_areas_hold_thirty_polygons_and_honour_the_etag() {
    let stack = real_stack().await;

    let response = stack.server.get("/api/map/areas").await;

    response.assert_status_ok();
    let etag = response.header("etag").to_str().unwrap().to_owned();
    let document = response.json::<Value>();
    let features = document["features"].as_array().unwrap();
    assert_eq!(features.len(), 30);
    assert!(
        features
            .iter()
            .all(|feature| feature["geometry"]["type"] == "Polygon")
    );
    let again = stack
        .server
        .get("/api/map/areas")
        .add_header("if-none-match", HeaderValue::from_str(&etag).unwrap())
        .await;
    again.assert_status(StatusCode::NOT_MODIFIED);
}

#[tokio::test]
async fn a_stopped_cache_degrades_to_postgres_instead_of_failing() {
    let stack = real_stack().await;
    stack
        .server
        .get("/api/areas?profile=coffee")
        .await
        .assert_status_ok();

    stack.valkey.stop().await.expect("valkey stops");

    let response = stack.server.get("/api/areas?profile=eatery").await;
    response.assert_status_ok();
    assert_eq!(
        response.json::<Value>()["data"].as_array().unwrap().len(),
        30
    );
}

#[tokio::test]
async fn a_closed_database_is_a_503_problem_without_driver_text() {
    let stack = real_stack().await;
    stack.valkey.stop().await.expect("valkey stops");
    stack.database.clone().close().await.expect("pool closes");

    let response = stack.server.get("/api/areas?profile=coffee").await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    response.assert_header("content-type", "application/problem+json");
    let text = response.text();
    assert!(!text.contains("pool") && !text.contains("postgres") && !text.contains("sqlx"));
    stack.server.get("/api/health").await.assert_status_ok();
}

#[tokio::test]
async fn the_real_map_boundaries_and_the_ranking_name_the_same_thirty_areas() {
    let stack = real_stack().await;
    let ranking = stack.server.get("/api/areas?profile=coffee").await;
    let map = stack.server.get("/api/map/areas").await;
    ranking.assert_status_ok();
    map.assert_status_ok();
    let (ranking, map) = (ranking.json::<Value>(), map.json::<Value>());

    let named = |rows: &Value, part: &str| {
        let mut found: Vec<(u64, String)> = rows
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                let row = if part.is_empty() { row } else { &row[part] };
                (
                    row["id"].as_u64().unwrap(),
                    row["name"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        found.sort();
        found
    };

    assert_eq!(
        named(&ranking["data"], ""),
        named(&map["features"], "properties")
    );
}
