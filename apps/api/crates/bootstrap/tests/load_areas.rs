#![cfg(feature = "integration")]

#[path = "common/db.rs"]
mod db;
#[path = "common/paths.rs"]
mod paths;
#[path = "common/real_seed.rs"]
mod real_seed;

use pandu_bootstrap::error::BootstrapError;
use pandu_bootstrap::loaders::load_areas;
use pandu_bootstrap::seed_model::AreaSeed;
use pandu_testkit::{TestPostgres, start_postgres};
use real_seed::real_seed;
use sea_orm::TransactionTrait;

async fn sync(postgres: &TestPostgres, areas: &[AreaSeed]) -> Result<(), BootstrapError> {
    let transaction = postgres.connection.begin().await?;
    load_areas(&transaction, areas).await?;
    transaction.commit().await?;
    Ok(())
}

async fn areas() -> Vec<AreaSeed> {
    real_seed().await.areas
}

#[tokio::test]
async fn stores_thirty_areas_and_sixty_factor_rows() {
    let postgres = start_postgres().await.expect("postgres container starts");
    sync(&postgres, &areas().await)
        .await
        .expect("load succeeds");
    assert_eq!(db::count(&postgres.connection, "area").await, 30);
    assert_eq!(db::count(&postgres.connection, "area_factor").await, 60);
}

#[tokio::test]
async fn running_twice_never_duplicates() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let seed = areas().await;
    sync(&postgres, &seed).await.expect("first load succeeds");
    sync(&postgres, &seed).await.expect("second load succeeds");
    assert_eq!(db::count(&postgres.connection, "area").await, 30);
    assert_eq!(db::count(&postgres.connection, "area_factor").await, 60);
}

#[tokio::test]
async fn stores_the_density_inputs_and_scaled_factors() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let seed = areas().await;
    sync(&postgres, &seed).await.expect("load succeeds");
    let columns = "population::text || '/' || area_m2::text || '/' || count_cafe::text || '/' || count_restaurant::text || '/' || count_snack::text";
    let stored: String = db::scalar(
        &postgres.connection,
        &format!("SELECT {columns} FROM area WHERE id = 5"),
    )
    .await;
    let area = &seed[5];
    let expected = format!(
        "{}/{}/{}/{}/{}",
        area.population, area.area_m2, area.count_cafe, area.count_restaurant, area.count_snack
    );
    assert_eq!(stored, expected);
    let factor: i32 = db::scalar(
        &postgres.connection,
        "SELECT factor_k FROM area_factor WHERE area_id = 5 AND profile = 'eatery'",
    )
    .await;
    assert_eq!(factor, area.profiles[1].factors.k);
}

#[tokio::test]
async fn round_trips_texts_arrays_and_geometry() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let seed = areas().await;
    sync(&postgres, &seed).await.expect("load succeeds");
    let reasons: Vec<String> = db::scalar(
        &postgres.connection,
        "SELECT reasons FROM area_factor WHERE area_id = 2 AND profile = 'coffee'",
    )
    .await;
    let risks: Vec<String> = db::scalar(
        &postgres.connection,
        "SELECT risks FROM area_factor WHERE area_id = 2 AND profile = 'coffee'",
    )
    .await;
    let shape: String = db::scalar(
        &postgres.connection,
        "SELECT geometry->>'type' FROM area WHERE id = 2",
    )
    .await;
    assert_eq!(reasons, seed[2].profiles[0].reasons);
    assert_eq!(risks, seed[2].profiles[0].risks);
    assert_eq!(shape, "Polygon");
}

#[tokio::test]
async fn a_changed_seed_updates_rows_in_place() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let mut seed = areas().await;
    sync(&postgres, &seed).await.expect("first load succeeds");
    seed[3].name = "Nama Baru".to_owned();
    seed[3].population += 1;
    seed[3].count_cafe += 2;
    seed[3].profiles[0].factors.d = 123_456;
    seed[3].profiles[0].reasons = vec!["alasan baru".to_owned()];
    sync(&postgres, &seed).await.expect("second load succeeds");
    assert_eq!(db::count(&postgres.connection, "area").await, 30);
    assert_eq!(db::count(&postgres.connection, "area_factor").await, 60);
    let name: String = db::scalar(&postgres.connection, "SELECT name FROM area WHERE id = 3").await;
    let population: i32 = db::scalar(
        &postgres.connection,
        "SELECT population FROM area WHERE id = 3",
    )
    .await;
    let factor: i32 = db::scalar(
        &postgres.connection,
        "SELECT factor_d FROM area_factor WHERE area_id = 3 AND profile = 'coffee'",
    )
    .await;
    let reasons: Vec<String> = db::scalar(
        &postgres.connection,
        "SELECT reasons FROM area_factor WHERE area_id = 3 AND profile = 'coffee'",
    )
    .await;
    assert_eq!(name, "Nama Baru");
    assert_eq!(population, seed[3].population);
    assert_eq!(factor, 123_456);
    assert_eq!(reasons, ["alasan baru"]);
}

#[tokio::test]
async fn an_unchanged_row_keeps_its_timestamp() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let mut seed = areas().await;
    sync(&postgres, &seed).await.expect("first load succeeds");
    let stamp = "SELECT updated_at::text FROM area WHERE id = ";
    let untouched_before: String = db::scalar(&postgres.connection, &format!("{stamp}7")).await;
    let touched_before: String = db::scalar(&postgres.connection, &format!("{stamp}8")).await;
    seed[8].area_m2 += 1;
    sync(&postgres, &seed).await.expect("second load succeeds");
    let untouched_after: String = db::scalar(&postgres.connection, &format!("{stamp}7")).await;
    let touched_after: String = db::scalar(&postgres.connection, &format!("{stamp}8")).await;
    assert_eq!(untouched_before, untouched_after);
    assert_ne!(touched_before, touched_after);
}

#[tokio::test]
async fn an_area_missing_from_the_seed_is_removed_with_its_factors() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let mut seed = areas().await;
    sync(&postgres, &seed).await.expect("first load succeeds");
    seed.truncate(29);
    sync(&postgres, &seed).await.expect("second load succeeds");
    assert_eq!(db::count(&postgres.connection, "area").await, 29);
    assert_eq!(db::count(&postgres.connection, "area_factor").await, 58);
}

#[tokio::test]
async fn an_empty_list_removes_every_area() {
    let postgres = start_postgres().await.expect("postgres container starts");
    sync(&postgres, &areas().await)
        .await
        .expect("first load succeeds");
    sync(&postgres, &[]).await.expect("empty load succeeds");
    assert_eq!(db::count(&postgres.connection, "area").await, 0);
    assert_eq!(db::count(&postgres.connection, "area_factor").await, 0);
}

#[tokio::test]
async fn a_duplicate_name_is_rejected_and_rolled_back() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let mut seed = areas().await;
    seed[4].name = seed[3].name.clone();
    let error = sync(&postgres, &seed)
        .await
        .expect_err("duplicate name fails");
    assert!(matches!(error, BootstrapError::Database(_)));
    assert_eq!(db::count(&postgres.connection, "area").await, 0);
}

#[tokio::test]
async fn a_factor_above_the_stored_range_is_rejected() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let mut seed = areas().await;
    seed[0].profiles[0].factors.a = 1_000_001;
    assert!(sync(&postgres, &seed).await.is_err());
    assert_eq!(db::count(&postgres.connection, "area").await, 0);
}

#[tokio::test]
async fn certain_competitors_above_all_competitors_are_rejected() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let mut seed = areas().await;
    seed[0].profiles[1].competitors_certain = seed[0].profiles[1].competitors + 1;
    assert!(sync(&postgres, &seed).await.is_err());
}
