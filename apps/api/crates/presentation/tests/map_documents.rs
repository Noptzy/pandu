use std::sync::Arc;
use std::time::Duration;

use axum::http::HeaderMap;
use pandu_application::area::MapUseCases;
use pandu_domain::StorageError;
use pandu_domain::area::{CrowdPullerKind, FnbCategory, MapPoints};
use pandu_presentation::map::MapDocuments;
use pandu_presentation::map::static_document::StaticDocument;
use pandu_presentation::problem::ApiError;
use pandu_testkit::{
    FakeAreaShapeRepository, FakeMapPointRepository, crowd_puller, fnb_point, sample_map_points,
    thirty_square_shapes,
};

const TTL: Duration = Duration::from_mins(10);

fn documents_with(
    ttl: Duration,
) -> (
    MapDocuments,
    FakeMapPointRepository,
    FakeAreaShapeRepository,
) {
    let points = FakeMapPointRepository::default().with_points(sample_map_points());
    let shapes = FakeAreaShapeRepository::default().with_shapes(thirty_square_shapes());
    let catalog = MapUseCases::new(points.clone(), shapes.clone());
    (
        MapDocuments::with_ttl(Arc::new(catalog), ttl),
        points,
        shapes,
    )
}

fn documents() -> (
    MapDocuments,
    FakeMapPointRepository,
    FakeAreaShapeRepository,
) {
    documents_with(TTL)
}

fn nothing() -> MapPoints {
    MapPoints {
        fnb_points: vec![],
        crowd_pullers: vec![],
    }
}

#[tokio::test]
async fn each_document_is_built_once_and_the_same_instance_is_returned() {
    let (documents, points, shapes) = documents();

    let first = documents.points().await.unwrap();
    let second = documents.points().await.unwrap();
    documents.areas().await.unwrap();
    documents.areas().await.unwrap();

    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(points.list_calls(), 1);
    assert_eq!(shapes.list_calls(), 1);
}

#[tokio::test]
async fn many_simultaneous_first_requests_read_the_store_once() {
    let (documents, points, _) = documents();

    let results = tokio::join!(
        documents.points(),
        documents.points(),
        documents.points(),
        documents.points(),
        documents.points(),
        documents.points(),
    );

    assert!(results.0.is_ok() && results.5.is_ok());
    assert_eq!(points.list_calls(), 1);
}

#[tokio::test]
async fn a_failed_build_is_retried_on_the_next_call() {
    let (documents, points, _) = documents();
    points.fail_next_with(StorageError::Unavailable);

    assert!(documents.points().await.is_err());
    assert!(documents.points().await.is_ok());
    assert_eq!(points.list_calls(), 2);
}

#[tokio::test]
async fn one_failing_document_does_not_block_the_other() {
    let (documents, points, shapes) = documents();
    points.fail_next_with(StorageError::Unavailable);

    assert!(documents.points().await.is_err());
    assert!(documents.areas().await.is_ok());
    assert_eq!(shapes.list_calls(), 1);
}

#[tokio::test]
async fn the_built_document_answers_with_a_body() {
    let (documents, ..) = documents();

    let response = documents.areas().await.unwrap().respond(&HeaderMap::new());

    assert_eq!(response.status(), 200);
}

#[tokio::test(start_paused = true)]
async fn a_document_is_rebuilt_once_its_time_to_live_has_passed() {
    let (documents, points, _) = documents();
    let first = documents.points().await.unwrap();

    tokio::time::advance(Duration::from_secs(599)).await;
    let still_fresh = documents.points().await.unwrap();
    tokio::time::advance(Duration::from_secs(1)).await;
    let rebuilt = documents.points().await.unwrap();

    assert!(Arc::ptr_eq(&first, &still_fresh));
    assert!(!Arc::ptr_eq(&first, &rebuilt));
    assert_eq!(points.list_calls(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_rebuilt_document_shows_what_changed_in_the_store() {
    let (documents, points, _) = documents_with(Duration::from_secs(30));
    let before = documents.points().await.unwrap();
    points.replace_points(MapPoints {
        fnb_points: vec![fnb_point(FnbCategory::Cafe, "Baru", 1)],
        crowd_pullers: vec![crowd_puller(CrowdPullerKind::Mall, "Mal", 2)],
    });

    tokio::time::advance(Duration::from_secs(31)).await;
    let after = documents.points().await.unwrap();

    let etag_of = |document: &Arc<StaticDocument>| {
        document.respond(&HeaderMap::new()).headers()["etag"].clone()
    };
    assert_ne!(etag_of(&before), etag_of(&after));
}

#[tokio::test(start_paused = true)]
async fn an_emptied_table_keeps_serving_the_last_good_document() {
    let (documents, points, _) = documents_with(Duration::from_secs(30));
    let before = documents.points().await.unwrap();
    points.replace_points(nothing());
    tokio::time::advance(Duration::from_secs(31)).await;

    let after = documents.points().await.unwrap();

    assert!(Arc::ptr_eq(&before, &after));
    assert_eq!(points.list_calls(), 2);
}

#[tokio::test]
async fn empty_points_are_a_503_and_are_neither_stored_nor_cached() {
    let (documents, points, _) = documents();
    points.replace_points(nothing());

    assert_eq!(documents.points().await.err(), Some(ApiError::Unavailable));
    assert_eq!(documents.points().await.err(), Some(ApiError::Unavailable));
    points.replace_points(sample_map_points());
    assert!(documents.points().await.is_ok());
    assert_eq!(points.list_calls(), 3);
}

#[tokio::test]
async fn a_single_point_in_one_layer_is_enough_to_serve() {
    let (documents, points, _) = documents();
    points.replace_points(MapPoints {
        fnb_points: vec![],
        crowd_pullers: vec![crowd_puller(CrowdPullerKind::School, "Sekolah", 1)],
    });

    assert!(documents.points().await.is_ok());
}

#[tokio::test]
async fn no_area_shapes_is_a_503_and_is_retried_until_they_exist() {
    let shapes = FakeAreaShapeRepository::default();
    let catalog = MapUseCases::new(FakeMapPointRepository::default(), shapes.clone());
    let documents = MapDocuments::with_ttl(Arc::new(catalog), TTL);

    assert_eq!(documents.areas().await.err(), Some(ApiError::Unavailable));
    let _ = shapes.clone().with_shapes(thirty_square_shapes());
    assert!(documents.areas().await.is_ok());
    assert_eq!(shapes.list_calls(), 2);
}

#[tokio::test]
async fn a_zero_time_to_live_rebuilds_on_every_call() {
    let (documents, points, _) = documents_with(Duration::ZERO);

    documents.points().await.unwrap();
    documents.points().await.unwrap();

    assert_eq!(points.list_calls(), 2);
}
