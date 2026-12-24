#![cfg(feature = "integration")]

#[path = "common/db.rs"]
mod db;
#[path = "common/paths.rs"]
mod paths;
#[path = "common/real_seed.rs"]
mod real_seed;

use pandu_bootstrap::error::BootstrapError;
use pandu_bootstrap::loaders::run_all;
use pandu_bootstrap::seed_model::SeedData;
use pandu_testkit::start_postgres;
use real_seed::real_seed;
use sea_orm::DatabaseConnection;

const LOADED: [i64; 4] = [30, 60, 5775, 2161];

async fn table_counts(connection: &DatabaseConnection) -> [i64; 4] {
    [
        db::count(connection, "area").await,
        db::count(connection, "area_factor").await,
        db::count(connection, "fnb_point").await,
        db::count(connection, "crowd_puller").await,
    ]
}

fn empty_seed() -> SeedData {
    SeedData {
        areas: Vec::new(),
        fnb_points: Vec::new(),
        crowd_pullers: Vec::new(),
    }
}

#[tokio::test]
async fn loads_the_real_seed_into_an_empty_database() {
    let postgres = start_postgres().await.expect("postgres container starts");
    assert_eq!(table_counts(&postgres.connection).await, [0, 0, 0, 0]);
    run_all(&postgres.connection, &real_seed().await)
        .await
        .expect("load succeeds");
    assert_eq!(table_counts(&postgres.connection).await, LOADED);
}

#[tokio::test]
async fn running_twice_keeps_the_row_counts() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let seed = real_seed().await;
    run_all(&postgres.connection, &seed)
        .await
        .expect("first run succeeds");
    run_all(&postgres.connection, &seed)
        .await
        .expect("second run succeeds");
    assert_eq!(table_counts(&postgres.connection).await, LOADED);
}

#[tokio::test]
async fn a_second_run_changes_no_row() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let seed = real_seed().await;
    run_all(&postgres.connection, &seed)
        .await
        .expect("first run succeeds");
    let stamps = "SELECT (SELECT max(updated_at)::text FROM area) || (SELECT max(updated_at)::text FROM area_factor)";
    let point_ids = "SELECT sum(id)::bigint FROM fnb_point";
    let before: (String, i64) = (
        db::scalar(&postgres.connection, stamps).await,
        db::scalar(&postgres.connection, point_ids).await,
    );
    run_all(&postgres.connection, &seed)
        .await
        .expect("second run succeeds");
    let after: (String, i64) = (
        db::scalar(&postgres.connection, stamps).await,
        db::scalar(&postgres.connection, point_ids).await,
    );
    assert_eq!(before, after);
}

#[tokio::test]
async fn a_failure_in_the_points_rolls_the_areas_back() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let mut seed = real_seed().await;
    seed.fnb_points[100].label = "bar".to_owned();
    let error = run_all(&postgres.connection, &seed)
        .await
        .expect_err("unknown category is rejected");
    assert!(matches!(error, BootstrapError::Database(_)));
    assert_eq!(table_counts(&postgres.connection).await, [0, 0, 0, 0]);
}

#[tokio::test]
async fn a_failed_second_run_keeps_the_first_load() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let mut seed = real_seed().await;
    run_all(&postgres.connection, &seed)
        .await
        .expect("first run succeeds");
    seed.areas[29].profiles[1].factors.g = 2_000_000;
    assert!(run_all(&postgres.connection, &seed).await.is_err());
    assert_eq!(table_counts(&postgres.connection).await, LOADED);
}

#[tokio::test]
async fn an_empty_seed_leaves_empty_tables_empty() {
    let postgres = start_postgres().await.expect("postgres container starts");
    run_all(&postgres.connection, &empty_seed())
        .await
        .expect("empty seed loads");
    assert_eq!(table_counts(&postgres.connection).await, [0, 0, 0, 0]);
}

#[tokio::test]
async fn an_empty_seed_clears_previously_loaded_rows() {
    let postgres = start_postgres().await.expect("postgres container starts");
    run_all(&postgres.connection, &real_seed().await)
        .await
        .expect("first run succeeds");
    run_all(&postgres.connection, &empty_seed())
        .await
        .expect("empty seed loads");
    assert_eq!(table_counts(&postgres.connection).await, [0, 0, 0, 0]);
}
