#[path = "common/fixture.rs"]
mod fixture;

use axum::http::StatusCode;
use fixture::fixture;
use pandu_domain::StorageError;
use pandu_domain::area::{CrowdPullerKind, FnbCategory, MapPoints};
use pandu_testkit::{crowd_puller, fnb_point};
use serde_json::Value;

async fn points() -> Value {
    fixture(true).0.get("/api/map/points").await.json::<Value>()
}

fn features(document: &Value) -> &Vec<Value> {
    document["features"].as_array().unwrap()
}

#[tokio::test]
async fn serves_one_feature_collection_with_food_points_before_pullers() {
    let document = points().await;

    assert_eq!(document["type"], "FeatureCollection");
    let layers: Vec<&str> = features(&document)
        .iter()
        .map(|feature| feature["properties"]["layer"].as_str().unwrap())
        .collect();
    assert_eq!(
        layers,
        ["fnb", "fnb", "fnb", "crowd_puller", "crowd_puller"]
    );
}

#[tokio::test]
async fn every_feature_has_the_exact_point_shape() {
    let document = points().await;

    let first = &features(&document)[0];
    assert_eq!(first["type"], "Feature");
    assert_eq!(first["geometry"]["type"], "Point");
    let coordinates = first["geometry"]["coordinates"].as_array().unwrap();
    assert!((coordinates[0].as_f64().unwrap() - 107.601).abs() < 1e-9);
    assert!((coordinates[1].as_f64().unwrap() + 6.9).abs() < 1e-9);
    assert_eq!(first["properties"]["kind"], "cafe");
    assert_eq!(first["properties"]["name"], "Kopi Satu");
    assert_eq!(first["properties"].as_object().unwrap().len(), 3);
    assert_eq!(first.as_object().unwrap().len(), 3);
}

#[tokio::test]
async fn kinds_cover_food_categories_and_crowd_puller_types() {
    let document = points().await;

    let kinds: Vec<&str> = features(&document)
        .iter()
        .map(|feature| feature["properties"]["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["cafe", "restaurant", "snack", "campus", "mall"]);
}

#[tokio::test]
async fn the_headers_say_geojson_cacheable_for_a_day_with_an_etag() {
    let response = fixture(true).0.get("/api/map/points").await;

    response.assert_status_ok();
    response.assert_header("content-type", "application/geo+json");
    response.assert_header("cache-control", "public, max-age=86400, must-revalidate");
    let etag = response.header("etag");
    let etag = etag.to_str().unwrap();
    assert!(etag.starts_with('"') && etag.ends_with('"'));
    assert!(!etag.starts_with("W/"));
}

#[tokio::test]
async fn awkward_names_and_extreme_coordinates_survive_serialization() {
    let (server, (_, _, points, _)) = fixture(true);
    let long_name = "x".repeat(10_000);
    let mut quirky = fnb_point(FnbCategory::Cafe, "Kopi \"Ajaib\" \\ ☕ 🚀\n\t baru", 1);
    quirky.lon = -180.0;
    quirky.lat = 90.0;
    points.replace_points(MapPoints {
        fnb_points: vec![quirky, fnb_point(FnbCategory::Snack, &long_name, 2)],
        crowd_pullers: vec![crowd_puller(CrowdPullerKind::School, "", 3)],
    });

    let document = server.get("/api/map/points").await.json::<Value>();

    let found = features(&document);
    assert_eq!(
        found[0]["properties"]["name"],
        "Kopi \"Ajaib\" \\ ☕ 🚀\n\t baru"
    );
    assert_eq!(found[0]["geometry"]["coordinates"][0], -180.0);
    assert_eq!(found[0]["geometry"]["coordinates"][1], 90.0);
    assert_eq!(
        found[1]["properties"]["name"].as_str().unwrap().len(),
        10_000
    );
    assert_eq!(found[2]["properties"]["name"], "");
}

#[tokio::test]
async fn the_full_real_size_of_7936_points_is_served() {
    let (server, (_, _, points, _)) = fixture(true);
    points.replace_points(MapPoints {
        fnb_points: (0..5_775)
            .map(|step| fnb_point(FnbCategory::Restaurant, "Warung", step))
            .collect(),
        crowd_pullers: (0..2_161)
            .map(|step| crowd_puller(CrowdPullerKind::Office, "Kantor", step))
            .collect(),
    });

    let response = server.get("/api/map/points").await;

    response.assert_status_ok();
    assert_eq!(features(&response.json::<Value>()).len(), 7_936);
}

#[tokio::test]
async fn the_query_string_is_ignored() {
    let response = fixture(true).0.get("/api/map/points?x=1&profile=tea").await;

    response.assert_status_ok();
}

#[tokio::test]
async fn other_methods_are_not_allowed() {
    let server = fixture(true).0;

    for response in [
        server.post("/api/map/points").await,
        server.put("/api/map/points").await,
        server.delete("/api/map/points").await,
    ] {
        response.assert_status(StatusCode::METHOD_NOT_ALLOWED);
        response.assert_header("content-type", "application/problem+json");
    }
}

#[tokio::test]
async fn an_unavailable_store_is_a_503_problem_and_is_not_remembered() {
    let (server, (_, _, points, _)) = fixture(true);
    points.fail_next_with(StorageError::Unavailable);

    let failed = server.get("/api/map/points").await;
    failed.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    failed.assert_header("content-type", "application/problem+json");
    assert_eq!(failed.json::<Value>()["code"], "UNAVAILABLE");

    server.get("/api/map/points").await.assert_status_ok();
    assert_eq!(points.list_calls(), 2);
}

#[tokio::test]
async fn corrupt_stored_points_are_a_500_without_the_stored_text() {
    let (server, (_, _, points, _)) = fixture(true);
    points.fail_next_with(StorageError::Corrupt(
        "kategori \"zzz\" tidak dikenal di fnb_point".to_owned(),
    ));

    let response = server.get("/api/map/points").await;

    response.assert_status(StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!response.text().contains("fnb_point") && !response.text().contains("zzz"));
}
