#![cfg(feature = "integration")]

#[path = "common/seeded.rs"]
mod seeded;

use pandu_domain::StorageError;
use pandu_domain::area::{CrowdPullerKind, FnbCategory, MapPointRepository};
use pandu_infrastructure::db::repository::SeaOrmMapPointRepository;
use pandu_testkit::start_postgres;
use sea_orm::ConnectionTrait;
use seeded::seeded_postgres;

const LON_RANGE: std::ops::RangeInclusive<f64> = 107.4..=107.9;
const LAT_RANGE: std::ops::RangeInclusive<f64> = -7.1..=-6.7;

#[tokio::test]
async fn returns_every_seeded_point_and_crowd_puller() {
    let postgres = seeded_postgres().await;
    let points = SeaOrmMapPointRepository::new(postgres.connection.clone())
        .list()
        .await
        .expect("lists");
    assert_eq!(points.fnb_points.len(), 5775);
    assert_eq!(points.crowd_pullers.len(), 2161);
}

#[tokio::test]
async fn counts_per_category_and_kind_match_the_seed() {
    let postgres = seeded_postgres().await;
    let points = SeaOrmMapPointRepository::new(postgres.connection.clone())
        .list()
        .await
        .expect("lists");
    let food = |category: FnbCategory| {
        points
            .fnb_points
            .iter()
            .filter(|point| point.category == category)
            .count()
    };
    assert_eq!(food(FnbCategory::Cafe), 1730);
    assert_eq!(food(FnbCategory::Restaurant), 3596);
    assert_eq!(food(FnbCategory::Snack), 449);
    let pullers = |kind: CrowdPullerKind| {
        points
            .crowd_pullers
            .iter()
            .filter(|puller| puller.kind == kind)
            .count()
    };
    assert_eq!(pullers(CrowdPullerKind::School), 1310);
    assert_eq!(pullers(CrowdPullerKind::Campus), 108);
    assert_eq!(pullers(CrowdPullerKind::Mall), 81);
    assert_eq!(pullers(CrowdPullerKind::Office), 662);
}

#[tokio::test]
async fn every_coordinate_lies_inside_bandung() {
    let postgres = seeded_postgres().await;
    let points = SeaOrmMapPointRepository::new(postgres.connection.clone())
        .list()
        .await
        .expect("lists");
    for point in &points.fnb_points {
        assert!(LON_RANGE.contains(&point.lon) && LAT_RANGE.contains(&point.lat));
    }
    for puller in &points.crowd_pullers {
        assert!(LON_RANGE.contains(&puller.lon) && LAT_RANGE.contains(&puller.lat));
    }
}

#[tokio::test]
async fn points_come_back_in_insertion_order_with_empty_names_kept() {
    let postgres = seeded_postgres().await;
    let connection = &postgres.connection;
    connection
        .execute_unprepared(
            "INSERT INTO crowd_puller (kind, name, lon, lat) VALUES ('mall', '', 107.6, -6.9)",
        )
        .await
        .expect("puller inserts");
    let points = SeaOrmMapPointRepository::new(connection.clone())
        .list()
        .await
        .expect("lists");
    let last = points.crowd_pullers.last().expect("a last puller");
    assert_eq!(last.kind, CrowdPullerKind::Mall);
    assert_eq!(last.name, "");
}

#[tokio::test]
async fn empty_tables_give_empty_lists() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let points = SeaOrmMapPointRepository::new(postgres.connection.clone())
        .list()
        .await
        .expect("lists");
    assert_eq!(points.fnb_points.len(), 0);
    assert_eq!(points.crowd_pullers.len(), 0);
}

#[tokio::test]
async fn a_category_the_code_does_not_know_is_corrupt() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let connection = &postgres.admin;
    connection
        .execute_unprepared("ALTER TABLE fnb_point DROP CONSTRAINT fnb_point_category_check")
        .await
        .expect("constraint is dropped");
    connection
        .execute_unprepared(
            "INSERT INTO fnb_point (category, name, lon, lat) VALUES ('bar', 'X', 107.6, -6.9)",
        )
        .await
        .expect("odd row inserts");
    let error = SeaOrmMapPointRepository::new(connection.clone())
        .list()
        .await
        .expect_err("category is unknown");
    assert!(matches!(error, StorageError::Corrupt(_)));
}

#[tokio::test]
async fn a_closed_connection_is_unavailable_not_a_panic() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let repository = SeaOrmMapPointRepository::new(postgres.connection.clone());
    postgres
        .connection
        .clone()
        .close()
        .await
        .expect("connection closes");
    assert_eq!(repository.list().await, Err(StorageError::Unavailable));
}
