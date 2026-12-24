#![cfg(feature = "integration")]

#[path = "common/seeded.rs"]
mod seeded;

use pandu_infrastructure::db::entities::crowd_puller;
use pandu_testkit::start_postgres;
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder};
use seeded::seeded_postgres;

#[tokio::test]
async fn reads_every_seeded_crowd_puller() {
    let postgres = seeded_postgres().await;
    let connection = &postgres.connection;
    assert_eq!(
        crowd_puller::Entity::find()
            .count(connection)
            .await
            .expect("counts"),
        2161
    );
    for (kind, expected) in [
        ("school", 1310),
        ("campus", 108),
        ("mall", 81),
        ("office", 662),
    ] {
        let count = crowd_puller::Entity::find()
            .filter(crowd_puller::Column::Kind.eq(kind))
            .count(connection)
            .await
            .expect("counts");
        assert_eq!(count, expected, "{kind}");
    }
}

#[tokio::test]
async fn maps_every_column_of_the_first_crowd_puller() {
    let postgres = seeded_postgres().await;
    let first = crowd_puller::Entity::find()
        .order_by_asc(crowd_puller::Column::Id)
        .one(&postgres.connection)
        .await
        .expect("query runs")
        .expect("a puller exists");
    assert!(first.id >= 1);
    assert!(["campus", "office", "mall", "school"].contains(&first.kind.as_str()));
    assert!((107.4..=107.9).contains(&first.lon));
    assert!((-7.1..=-6.7).contains(&first.lat));
    assert!(first.created_at.timestamp() > 0);
}

#[tokio::test]
async fn an_empty_table_reads_as_empty() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let rows = crowd_puller::Entity::find()
        .all(&postgres.connection)
        .await
        .expect("query runs");
    assert_eq!(rows.len(), 0);
}

#[tokio::test]
async fn an_id_that_does_not_exist_finds_nothing() {
    let postgres = seeded_postgres().await;
    for id in [0, -1, i64::MAX] {
        let found = crowd_puller::Entity::find_by_id(id)
            .one(&postgres.connection)
            .await
            .expect("query runs");
        assert_eq!(found, None, "{id}");
    }
}
