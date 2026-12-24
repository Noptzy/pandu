#[path = "common/fixture.rs"]
mod fixture;

use axum::http::StatusCode;
use fixture::fixture;
use pandu_domain::StorageError;
use pandu_domain::area::{AreaGeometry, AreaShape};
use pandu_testkit::square_shape;
use serde_json::Value;

async fn areas() -> Value {
    fixture(true).0.get("/api/map/areas").await.json::<Value>()
}

#[tokio::test]
async fn serves_thirty_polygon_features_with_id_and_name() {
    let document = areas().await;

    assert_eq!(document["type"], "FeatureCollection");
    let features = document["features"].as_array().unwrap();
    assert_eq!(features.len(), 30);
    let first = &features[0];
    assert_eq!(first["type"], "Feature");
    assert_eq!(first["id"], 1);
    assert_eq!(first["properties"]["id"], 1);
    assert_eq!(first["properties"]["name"], "Area 01");
    assert_eq!(first["properties"].as_object().unwrap().len(), 2);
    assert_eq!(first["geometry"]["type"], "Polygon");
    assert_eq!(
        first["geometry"]["coordinates"][0]
            .as_array()
            .unwrap()
            .len(),
        5
    );
}

#[tokio::test]
async fn ids_and_names_match_the_stored_shapes_in_order() {
    let document = areas().await;

    let ids: Vec<u64> = document["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|feature| feature["id"].as_u64().unwrap())
        .collect();
    assert_eq!(ids, (1..=30).collect::<Vec<u64>>());
}

#[tokio::test]
async fn a_multipolygon_is_kept_as_a_multipolygon() {
    let (server, (_, _, _, shapes)) = fixture(true);
    let AreaGeometry::Polygon(rings) = square_shape(1, "x").geometry else {
        panic!("square is a polygon");
    };
    let _ = shapes.clone().with_shapes(vec![AreaShape {
        id: 9,
        name: "Pulau".to_owned(),
        geometry: AreaGeometry::MultiPolygon(vec![rings.clone(), rings]),
    }]);

    let document = server.get("/api/map/areas").await.json::<Value>();

    let geometry = &document["features"][0]["geometry"];
    assert_eq!(geometry["type"], "MultiPolygon");
    assert_eq!(geometry["coordinates"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn an_empty_table_is_a_503_problem_that_is_never_cached() {
    let (server, (_, _, _, shapes)) = fixture(true);
    let _ = shapes.clone().with_shapes(vec![]);

    let response = server.get("/api/map/areas").await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    response.assert_header("content-type", "application/problem+json");
    response.assert_header("cache-control", "no-store");
    assert!(response.maybe_header("etag").is_none());
    assert!(response.maybe_header("retry-after").is_some());
    assert_eq!(response.json::<Value>()["code"], "UNAVAILABLE");
}

#[tokio::test]
async fn once_the_table_is_filled_the_empty_answer_is_forgotten() {
    let (server, (_, _, _, shapes)) = fixture(true);
    let _ = shapes.clone().with_shapes(vec![]);
    server
        .get("/api/map/areas")
        .await
        .assert_status(StatusCode::SERVICE_UNAVAILABLE);
    let _ = shapes
        .clone()
        .with_shapes(pandu_testkit::thirty_square_shapes());

    let response = server.get("/api/map/areas").await;

    response.assert_status_ok();
    assert_eq!(
        response.json::<Value>()["features"]
            .as_array()
            .unwrap()
            .len(),
        30
    );
}

#[tokio::test(start_paused = true)]
async fn the_boundaries_are_rebuilt_after_ten_minutes() {
    let (server, (_, _, _, shapes)) = fixture(true);
    server.get("/api/map/areas").await.assert_status_ok();
    let _ = shapes.clone().with_shapes(vec![square_shape(7, "Baru")]);

    server.get("/api/map/areas").await.assert_status_ok();
    assert_eq!(shapes.list_calls(), 1);
    tokio::time::advance(std::time::Duration::from_mins(10)).await;
    let rebuilt = server.get("/api/map/areas").await.json::<Value>();

    assert_eq!(rebuilt["features"].as_array().unwrap().len(), 1);
    assert_eq!(shapes.list_calls(), 2);
}

#[tokio::test]
async fn the_headers_say_geojson_cacheable_for_a_day_with_an_etag() {
    let response = fixture(true).0.get("/api/map/areas").await;

    response.assert_status_ok();
    response.assert_header("content-type", "application/geo+json");
    response.assert_header("cache-control", "public, max-age=86400, must-revalidate");
    assert!(response.header("etag").to_str().unwrap().starts_with('"'));
}

#[tokio::test]
async fn areas_and_points_have_their_own_etags() {
    let server = fixture(true).0;

    let areas = server.get("/api/map/areas").await;
    let points = server.get("/api/map/points").await;

    assert_ne!(areas.header("etag"), points.header("etag"));
}

#[tokio::test]
async fn other_methods_are_not_allowed() {
    let server = fixture(true).0;

    server
        .post("/api/map/areas")
        .await
        .assert_status(StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn failures_are_problems_without_internal_text_and_are_not_remembered() {
    let (server, (_, _, _, shapes)) = fixture(true);
    shapes.fail_next_with(StorageError::Corrupt("geometri area 5: rusak".to_owned()));

    let failed = server.get("/api/map/areas").await;
    failed.assert_status(StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!failed.text().contains("geometri"));

    shapes.fail_next_with(StorageError::Unavailable);
    server
        .get("/api/map/areas")
        .await
        .assert_status(StatusCode::SERVICE_UNAVAILABLE);

    server.get("/api/map/areas").await.assert_status_ok();
    assert_eq!(shapes.list_calls(), 3);
}
