#[path = "common/fixture.rs"]
mod fixture;

use std::time::Duration;

use axum::http::StatusCode;
use axum_test::TestServer;
use fixture::fixture;
use pandu_domain::area::{FnbCategory, MapPoints};
use pandu_testkit::{fnb_point, sample_map_points};
use serde_json::Value;

async fn etag_of(server: &TestServer) -> String {
    server
        .get("/api/map/points")
        .await
        .header("etag")
        .to_str()
        .unwrap()
        .to_owned()
}

fn nothing() -> MapPoints {
    MapPoints {
        fnb_points: vec![],
        crowd_pullers: vec![],
    }
}

fn feature_count(document: &Value) -> usize {
    document["features"].as_array().unwrap().len()
}

#[tokio::test]
async fn empty_layers_are_a_503_problem_that_is_never_cached() {
    let (server, (_, _, points, _)) = fixture(true);
    points.replace_points(nothing());

    let response = server.get("/api/map/points").await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    response.assert_header("content-type", "application/problem+json");
    response.assert_header("cache-control", "no-store");
    assert!(response.maybe_header("etag").is_none());
    assert_eq!(response.json::<Value>()["code"], "UNAVAILABLE");
}

#[tokio::test]
async fn an_empty_answer_is_not_remembered_once_points_arrive() {
    let (server, (_, _, points, _)) = fixture(true);
    points.replace_points(nothing());
    server
        .get("/api/map/points")
        .await
        .assert_status(StatusCode::SERVICE_UNAVAILABLE);
    points.replace_points(sample_map_points());

    let response = server.get("/api/map/points").await;

    response.assert_status_ok();
    assert_eq!(feature_count(&response.json::<Value>()), 5);
}

#[tokio::test(start_paused = true)]
async fn the_document_is_rebuilt_after_ten_minutes_and_shows_new_data() {
    let (server, (_, _, points, _)) = fixture(true);
    let before = etag_of(&server).await;
    points.replace_points(MapPoints {
        fnb_points: vec![fnb_point(FnbCategory::Cafe, "Hanya Satu", 1)],
        crowd_pullers: vec![],
    });

    assert_eq!(etag_of(&server).await, before);
    tokio::time::advance(Duration::from_mins(10)).await;
    let after = server.get("/api/map/points").await;

    after.assert_status_ok();
    assert_ne!(after.header("etag").to_str().unwrap(), before);
    assert_eq!(feature_count(&after.json::<Value>()), 1);
    assert_eq!(points.list_calls(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_client_holding_the_old_etag_gets_the_new_document_after_a_rebuild() {
    let (server, (_, _, points, _)) = fixture(true);
    let old = etag_of(&server).await;
    points.replace_points(MapPoints {
        fnb_points: vec![fnb_point(FnbCategory::Snack, "Pengganti", 9)],
        crowd_pullers: vec![],
    });
    tokio::time::advance(Duration::from_mins(11)).await;

    let response = server
        .get("/api/map/points")
        .add_header("if-none-match", old.as_str())
        .await;

    response.assert_status_ok();
}
