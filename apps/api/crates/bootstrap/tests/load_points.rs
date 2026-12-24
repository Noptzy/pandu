#![cfg(feature = "integration")]

#[path = "common/db.rs"]
mod db;
#[path = "common/paths.rs"]
mod paths;
#[path = "common/real_seed.rs"]
mod real_seed;

use pandu_bootstrap::error::BootstrapError;
use pandu_bootstrap::loaders::{PointTable, load_points};
use pandu_bootstrap::seed_model::PointSeed;
use pandu_infrastructure::db::entities::{crowd_puller, fnb_point};
use pandu_testkit::{TestPostgres, start_postgres};
use real_seed::real_seed;
use sea_orm::TransactionTrait;

async fn sync<E: PointTable>(
    postgres: &TestPostgres,
    points: &[PointSeed],
) -> Result<(), BootstrapError> {
    let transaction = postgres.connection.begin().await?;
    load_points::<E>(&transaction, points).await?;
    transaction.commit().await?;
    Ok(())
}

fn point(label: &str, name: &str, lon: f64, lat: f64) -> PointSeed {
    PointSeed {
        label: label.to_owned(),
        name: name.to_owned(),
        lon,
        lat,
    }
}

#[tokio::test]
async fn stores_every_food_point_and_crowd_puller() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let seed = real_seed().await;
    sync::<fnb_point::Entity>(&postgres, &seed.fnb_points)
        .await
        .expect("food points load");
    sync::<crowd_puller::Entity>(&postgres, &seed.crowd_pullers)
        .await
        .expect("pullers load");
    assert_eq!(db::count(&postgres.connection, "fnb_point").await, 5775);
    assert_eq!(db::count(&postgres.connection, "crowd_puller").await, 2161);
}

#[tokio::test]
async fn running_twice_never_duplicates_and_keeps_ids() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let seed = real_seed().await;
    sync::<fnb_point::Entity>(&postgres, &seed.fnb_points)
        .await
        .expect("first load succeeds");
    let ids = "SELECT sum(id)::bigint FROM fnb_point";
    let before: i64 = db::scalar(&postgres.connection, ids).await;
    sync::<fnb_point::Entity>(&postgres, &seed.fnb_points)
        .await
        .expect("second load succeeds");
    assert_eq!(db::count(&postgres.connection, "fnb_point").await, 5775);
    assert_eq!(db::scalar::<i64>(&postgres.connection, ids).await, before);
}

#[tokio::test]
async fn one_table_load_leaves_the_other_untouched() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let seed = real_seed().await;
    sync::<crowd_puller::Entity>(&postgres, &seed.crowd_pullers)
        .await
        .expect("pullers load");
    assert_eq!(db::count(&postgres.connection, "fnb_point").await, 0);
}

#[tokio::test]
async fn coordinates_and_empty_names_round_trip_exactly() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let points = [point("cafe", "", 107.612_345_6, -6.912_345_6)];
    sync::<fnb_point::Entity>(&postgres, &points)
        .await
        .expect("load succeeds");
    let lon: f64 = db::scalar(&postgres.connection, "SELECT lon FROM fnb_point").await;
    let lat: f64 = db::scalar(&postgres.connection, "SELECT lat FROM fnb_point").await;
    let name: String = db::scalar(&postgres.connection, "SELECT name FROM fnb_point").await;
    assert_eq!((lon, lat), (107.612_345_6, -6.912_345_6));
    assert_eq!(name, "");
}

#[tokio::test]
async fn a_renamed_point_replaces_the_old_row() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let mut points = real_seed().await.fnb_points;
    sync::<fnb_point::Entity>(&postgres, &points)
        .await
        .expect("first load succeeds");
    points[0].name = "Nama Baru".to_owned();
    sync::<fnb_point::Entity>(&postgres, &points)
        .await
        .expect("second load succeeds");
    assert_eq!(db::count(&postgres.connection, "fnb_point").await, 5775);
    let renamed: i64 = db::scalar(
        &postgres.connection,
        "SELECT count(*) FROM fnb_point WHERE name = 'Nama Baru'",
    )
    .await;
    assert_eq!(renamed, 1);
}

#[tokio::test]
async fn points_missing_from_the_seed_are_removed() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let mut points = real_seed().await.crowd_pullers;
    sync::<crowd_puller::Entity>(&postgres, &points)
        .await
        .expect("first load succeeds");
    points.truncate(2000);
    sync::<crowd_puller::Entity>(&postgres, &points)
        .await
        .expect("second load succeeds");
    assert_eq!(db::count(&postgres.connection, "crowd_puller").await, 2000);
}

#[tokio::test]
async fn a_new_point_is_added_without_touching_the_rest() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let mut points = real_seed().await.fnb_points;
    sync::<fnb_point::Entity>(&postgres, &points)
        .await
        .expect("first load succeeds");
    points.push(point("snack", "Baru", 107.5, -6.9));
    sync::<fnb_point::Entity>(&postgres, &points)
        .await
        .expect("second load succeeds");
    assert_eq!(db::count(&postgres.connection, "fnb_point").await, 5776);
}

#[tokio::test]
async fn an_empty_list_removes_every_point() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let points = real_seed().await.fnb_points;
    sync::<fnb_point::Entity>(&postgres, &points)
        .await
        .expect("first load succeeds");
    sync::<fnb_point::Entity>(&postgres, &[])
        .await
        .expect("empty load succeeds");
    assert_eq!(db::count(&postgres.connection, "fnb_point").await, 0);
}

#[tokio::test]
async fn the_same_point_twice_in_one_load_is_stored_once() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let points = [
        point("cafe", "Kembar", 107.5, -6.9),
        point("cafe", "Kembar", 107.5, -6.9),
    ];
    sync::<fnb_point::Entity>(&postgres, &points)
        .await
        .expect("load succeeds");
    assert_eq!(db::count(&postgres.connection, "fnb_point").await, 1);
}

#[tokio::test]
async fn the_same_place_in_two_categories_is_stored_twice() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let points = [
        point("cafe", "Satu", 107.5, -6.9),
        point("snack", "Satu", 107.5, -6.9),
    ];
    sync::<fnb_point::Entity>(&postgres, &points)
        .await
        .expect("load succeeds");
    assert_eq!(db::count(&postgres.connection, "fnb_point").await, 2);
}

#[tokio::test]
async fn an_unknown_category_is_rejected_and_rolled_back() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let points = [
        point("cafe", "Baik", 107.5, -6.9),
        point("bar", "Salah", 107.5, -6.9),
    ];
    let error = sync::<fnb_point::Entity>(&postgres, &points)
        .await
        .expect_err("bad category fails");
    assert!(matches!(error, BootstrapError::Database(_)));
    assert_eq!(db::count(&postgres.connection, "fnb_point").await, 0);
}
