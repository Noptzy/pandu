#![cfg(feature = "integration")]

#[path = "common/seeded.rs"]
mod seeded;

use pandu_infrastructure::db::entities::{area, area_factor};
use sea_orm::{EntityTrait, ModelTrait, PaginatorTrait, QueryOrder};
use seeded::seeded_postgres;

#[tokio::test]
async fn reads_thirty_areas_in_id_order() {
    let postgres = seeded_postgres().await;
    let rows = area::Entity::find()
        .order_by_asc(area::Column::Id)
        .all(&postgres.connection)
        .await
        .expect("areas are read");
    let ids: Vec<i16> = rows.iter().map(|row| row.id).collect();
    assert_eq!(ids, (0..30).collect::<Vec<i16>>());
}

#[tokio::test]
async fn maps_every_column_of_one_area() {
    let postgres = seeded_postgres().await;
    let sukasari = area::Entity::find_by_id(0_i16)
        .one(&postgres.connection)
        .await
        .expect("query runs")
        .expect("area 0 exists");
    assert_eq!(sukasari.name, "Sukasari");
    assert_eq!(sukasari.population, 79_226);
    assert_eq!(sukasari.area_m2, 6_260_000);
    assert_eq!(sukasari.count_cafe, 57);
    assert_eq!(sukasari.count_restaurant, 137);
    assert_eq!(sukasari.count_snack, 12);
    assert!(sukasari.geometry.is_object());
    assert!(sukasari.updated_at >= sukasari.created_at);
}

#[tokio::test]
async fn an_id_that_does_not_exist_finds_nothing() {
    let postgres = seeded_postgres().await;
    for id in [30_i16, -1, i16::MAX] {
        let found = area::Entity::find_by_id(id)
            .one(&postgres.connection)
            .await
            .expect("query runs");
        assert_eq!(found, None, "{id}");
    }
}

#[tokio::test]
async fn each_area_relates_to_its_two_profile_rows() {
    let postgres = seeded_postgres().await;
    let sukasari = area::Entity::find_by_id(0_i16)
        .one(&postgres.connection)
        .await
        .expect("query runs")
        .expect("area 0 exists");
    let factors = sukasari
        .find_related(area_factor::Entity)
        .all(&postgres.connection)
        .await
        .expect("related rows are read");
    let mut profiles: Vec<&str> = factors.iter().map(|row| row.profile.as_str()).collect();
    profiles.sort_unstable();
    assert_eq!(profiles, ["coffee", "eatery"]);
    assert_eq!(
        area::Entity::find()
            .count(&postgres.connection)
            .await
            .expect("counts"),
        30
    );
}
