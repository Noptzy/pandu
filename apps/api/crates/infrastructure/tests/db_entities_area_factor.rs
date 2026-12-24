#![cfg(feature = "integration")]

#[path = "common/seeded.rs"]
mod seeded;

use pandu_infrastructure::db::entities::{area, area_factor};
use sea_orm::{ColumnTrait, EntityTrait, ModelTrait, PaginatorTrait, QueryFilter};
use seeded::seeded_postgres;

#[tokio::test]
async fn reads_sixty_rows_thirty_per_profile() {
    let postgres = seeded_postgres().await;
    let connection = &postgres.connection;
    assert_eq!(
        area_factor::Entity::find()
            .count(connection)
            .await
            .expect("counts"),
        60
    );
    for profile in ["coffee", "eatery"] {
        let count = area_factor::Entity::find()
            .filter(area_factor::Column::Profile.eq(profile))
            .count(connection)
            .await
            .expect("counts");
        assert_eq!(count, 30, "{profile}");
    }
}

#[tokio::test]
async fn finds_a_row_by_its_composite_key() {
    let postgres = seeded_postgres().await;
    let row = area_factor::Entity::find_by_id((0_i16, "coffee".to_owned()))
        .one(&postgres.connection)
        .await
        .expect("query runs")
        .expect("row exists");
    assert_eq!(row.factor_d, 379_310);
    assert_eq!(row.factor_g, 655_172);
    assert_eq!(row.confidence, "Tinggi");
    assert_eq!(row.competitors, 80);
    assert_eq!(row.competitors_certain, 58);
    assert_eq!(row.potential_customers, 64_860);
}

#[tokio::test]
async fn text_arrays_come_back_as_vectors() {
    let postgres = seeded_postgres().await;
    let row = area_factor::Entity::find_by_id((0_i16, "coffee".to_owned()))
        .one(&postgres.connection)
        .await
        .expect("query runs")
        .expect("row exists");
    assert_eq!(row.reasons.len(), 2);
    assert!(row.reasons[0].starts_with("Daya beli"));
    assert_ne!(row.risks.len(), 0);
}

#[tokio::test]
async fn a_key_that_does_not_exist_finds_nothing() {
    let postgres = seeded_postgres().await;
    for key in [
        (0, "bakery".to_owned()),
        (30, "coffee".to_owned()),
        (0, String::new()),
    ] {
        let found = area_factor::Entity::find_by_id(key.clone())
            .one(&postgres.connection)
            .await
            .expect("query runs");
        assert_eq!(found, None, "{key:?}");
    }
}

#[tokio::test]
async fn every_row_belongs_to_an_area() {
    let postgres = seeded_postgres().await;
    let row = area_factor::Entity::find_by_id((5_i16, "eatery".to_owned()))
        .one(&postgres.connection)
        .await
        .expect("query runs")
        .expect("row exists");
    let owner = row
        .find_related(area::Entity)
        .one(&postgres.connection)
        .await
        .expect("query runs")
        .expect("owner exists");
    assert_eq!(owner.id, 5);
}
