#[path = "common/fixture.rs"]
mod fixture;

use axum::http::{HeaderValue, StatusCode};
use axum_test::TestServer;
use fixture::fixture;
use pandu_domain::area::{FnbCategory, MapPoints};
use pandu_testkit::fnb_point;

async fn etag_of(server: &TestServer) -> String {
    server
        .get("/api/map/points")
        .await
        .header("etag")
        .to_str()
        .unwrap()
        .to_owned()
}

async fn status_with(server: &TestServer, if_none_match: &str) -> StatusCode {
    server
        .get("/api/map/points")
        .add_header(
            "if-none-match",
            HeaderValue::from_bytes(if_none_match.as_bytes()).unwrap(),
        )
        .await
        .status_code()
}

#[tokio::test]
async fn two_requests_get_the_same_etag() {
    let server = fixture(true).0;

    assert_eq!(etag_of(&server).await, etag_of(&server).await);
}

#[tokio::test]
async fn the_etag_is_the_same_across_separately_started_servers_with_the_same_data() {
    assert_eq!(
        etag_of(&fixture(true).0).await,
        etag_of(&fixture(true).0).await
    );
}

#[tokio::test]
async fn the_etag_changes_when_the_data_differs() {
    let before = etag_of(&fixture(true).0).await;
    let mut changed = MapPoints {
        fnb_points: vec![fnb_point(FnbCategory::Cafe, "Satu-satunya", 1)],
        crowd_pullers: vec![],
    };
    let (second_server, (_, _, second_points, _)) = fixture(true);
    second_points.replace_points(changed.clone());
    let second = etag_of(&second_server).await;
    changed.fnb_points[0].name.push('!');
    let (third_server, (_, _, third_points, _)) = fixture(true);
    third_points.replace_points(changed);
    let third = etag_of(&third_server).await;

    assert_ne!(before, second);
    assert_ne!(second, third);
    assert_ne!(before, third);
}

#[tokio::test]
async fn the_etag_has_the_size_and_a_sixteen_digit_hash() {
    let etag = etag_of(&fixture(true).0).await;

    let inner = etag.trim_matches('"');
    let (size, hash) = inner.split_once('-').unwrap();
    assert!(usize::from_str_radix(size, 16).unwrap() > 0);
    assert_eq!(hash.len(), 16);
    assert!(hash.chars().all(|digit| digit.is_ascii_hexdigit()));
}

#[tokio::test]
async fn a_matching_if_none_match_gets_an_empty_304_that_keeps_the_cache_headers() {
    let server = fixture(true).0;
    let etag = etag_of(&server).await;

    let response = server
        .get("/api/map/points")
        .add_header("if-none-match", HeaderValue::from_str(&etag).unwrap())
        .await;

    response.assert_status(StatusCode::NOT_MODIFIED);
    assert!(response.as_bytes().is_empty());
    response.assert_header("etag", etag.as_str());
    response.assert_header("cache-control", "public, max-age=86400, must-revalidate");
    assert!(response.maybe_header("content-type").is_none());
}

#[tokio::test]
async fn weak_star_and_listed_forms_all_match() {
    let server = fixture(true).0;
    let etag = etag_of(&server).await;

    for header in [
        format!("W/{etag}"),
        "*".to_owned(),
        format!("\"lain\", {etag}"),
        format!("{etag} , \"lain\""),
        format!("  {etag}  "),
        format!("\"lain\",W/{etag},\"yang-lain\""),
    ] {
        assert_eq!(
            status_with(&server, &header).await,
            StatusCode::NOT_MODIFIED,
            "{header}"
        );
    }
}

#[tokio::test]
async fn anything_else_gets_the_full_document() {
    let server = fixture(true).0;
    let etag = etag_of(&server).await;
    let unquoted = etag.trim_matches('"').to_owned();

    for header in [
        "\"salah\"".to_owned(),
        unquoted,
        String::new(),
        ",".to_owned(),
        "W/".to_owned(),
        format!("{etag}x"),
        "\u{e9}".to_owned(),
    ] {
        assert_eq!(
            status_with(&server, &header).await,
            StatusCode::OK,
            "{header:?}"
        );
    }
}

#[tokio::test]
async fn a_changed_etag_in_the_header_gets_the_new_document() {
    let server = fixture(true).0;
    let etag = etag_of(&server).await;
    let stale = format!("\"0-{:016x}\"", 1);

    assert_ne!(stale, etag);
    assert_eq!(status_with(&server, &stale).await, StatusCode::OK);
}

#[tokio::test]
async fn a_304_is_also_given_for_areas_and_only_with_their_own_etag() {
    let server = fixture(true).0;
    let areas_etag = server
        .get("/api/map/areas")
        .await
        .header("etag")
        .to_str()
        .unwrap()
        .to_owned();
    let points_etag = etag_of(&server).await;

    let same = server
        .get("/api/map/areas")
        .add_header("if-none-match", HeaderValue::from_str(&areas_etag).unwrap())
        .await;
    let other = server
        .get("/api/map/areas")
        .add_header(
            "if-none-match",
            HeaderValue::from_str(&points_etag).unwrap(),
        )
        .await;

    same.assert_status(StatusCode::NOT_MODIFIED);
    other.assert_status_ok();
}

#[tokio::test]
async fn the_document_is_built_once_and_later_data_changes_are_not_served() {
    let (server, (_, _, points, _)) = fixture(true);
    let before = etag_of(&server).await;
    points.replace_points(MapPoints {
        fnb_points: vec![],
        crowd_pullers: vec![],
    });

    assert_eq!(etag_of(&server).await, before);
    assert_eq!(points.list_calls(), 1);
}
