#![cfg(feature = "integration")]

#[path = "common/seeded.rs"]
mod seeded;

use pandu_infrastructure::db::entities::fnb_point;
use pandu_testkit::start_postgres;
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder};
use seeded::seeded_postgres;

#[tokio::test]
async fn reads_every_seeded_point() {
    let postgres = seeded_postgres().await;
    let connection = &postgres.connection;
    assert_eq!(
        fnb_point::Entity::find()
            .count(connection)
            .await
            .expect("counts"),
        5775
    );
    for (category, expected) in [("cafe", 1730), ("restaurant", 3596), ("snack", 449)] {
        let count = fnb_point::Entity::find()
            .filter(fnb_point::Column::Category.eq(category))
            .count(connection)
            .await
            .expect("counts");
        assert_eq!(count, expected, "{category}");
    }
}

#[tokio::test]
async fn maps_every_column_of_the_first_point() {
    let postgres = seeded_postgres().await;
    let first = fnb_point::Entity::find()
        .order_by_asc(fnb_point::Column::Id)
        .one(&postgres.connection)
        .await
        .expect("query runs")
        .expect("a point exists");
    assert!(first.id >= 1);
    assert!(["cafe", "restaurant", "snack"].contains(&first.category.as_str()));
    assert!((107.4..=107.9).contains(&first.lon));
    assert!((-7.1..=-6.7).contains(&first.lat));
    assert!(first.created_at.timestamp() > 0);
}

#[tokio::test]
async fn an_empty_table_reads_as_empty() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let rows = fnb_point::Entity::find()
        .all(&postgres.connection)
        .await
        .expect("query runs");
    assert_eq!(rows.len(), 0);
}

#[tokio::test]
async fn an_id_that_does_not_exist_finds_nothing() {
    let postgres = seeded_postgres().await;
    for id in [0, -1, i64::MAX] {
        let found = fnb_point::Entity::find_by_id(id)
            .one(&postgres.connection)
            .await
            .expect("query runs");
        assert_eq!(found, None, "{id}");
    }
}
