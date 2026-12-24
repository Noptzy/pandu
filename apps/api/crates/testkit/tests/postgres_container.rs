#![cfg(feature = "integration")]

use pandu_migration::Migrator;
use pandu_testkit::start_postgres;
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use sea_orm_migration::MigratorTrait;

async fn scalar_i32(db: &impl ConnectionTrait, sql: &str) -> i32 {
    let row = db
        .query_one(Statement::from_string(DbBackend::Postgres, sql))
        .await
        .expect("query runs")
        .expect("query returns a row");
    row.try_get("", "value").expect("value is an integer")
}

#[tokio::test]
async fn answers_select_one() {
    let postgres = start_postgres().await.expect("postgres container starts");
    assert_eq!(
        scalar_i32(&postgres.connection, "SELECT 1 AS value").await,
        1
    );
}

#[tokio::test]
async fn runs_postgres_17() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let major = scalar_i32(
        &postgres.connection,
        "SELECT current_setting('server_version_num')::int / 10000 AS value",
    )
    .await;
    assert_eq!(major, 17);
}

#[tokio::test]
async fn applies_migrations_on_start() {
    let postgres = start_postgres().await.expect("postgres container starts");
    let tracked = scalar_i32(
        &postgres.connection,
        "SELECT count(*)::int AS value FROM information_schema.tables WHERE table_name = 'seaql_migrations'",
    )
    .await;
    assert_eq!(tracked, 1);
}

#[tokio::test]
async fn migrates_down_and_up_again() {
    let postgres = start_postgres().await.expect("postgres container starts");
    Migrator::down(&postgres.admin, None)
        .await
        .expect("down succeeds");
    Migrator::up(&postgres.admin, None)
        .await
        .expect("up succeeds again");
}
