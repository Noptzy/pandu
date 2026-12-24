use pandu_migration::Migrator;
use sea_orm_migration::MigratorTrait;

use crate::support::{TABLES, area, count, roll_back_and_forward, run, started, table_exists};

#[tokio::test]
async fn up_creates_the_four_tables() {
    let postgres = started().await;
    for table in TABLES {
        assert!(table_exists(&postgres.admin, table).await, "{table}");
    }
}

#[tokio::test]
async fn up_down_up_leaves_the_tables_in_place() {
    let postgres = started().await;
    Migrator::down(&postgres.admin, None)
        .await
        .expect("down succeeds");
    for table in TABLES {
        assert!(!table_exists(&postgres.admin, table).await, "{table}");
    }
    Migrator::up(&postgres.admin, None)
        .await
        .expect("second up succeeds");
    for table in TABLES {
        assert!(table_exists(&postgres.admin, table).await, "{table}");
    }
}

#[tokio::test]
async fn up_twice_changes_nothing() {
    let postgres = started().await;
    run(&postgres.admin, &area(1, "A"))
        .await
        .expect("area inserts");
    Migrator::up(&postgres.admin, None)
        .await
        .expect("second up succeeds");
    assert_eq!(count(&postgres.admin, "area").await, 1);
}

#[tokio::test]
async fn down_twice_is_harmless() {
    let postgres = started().await;
    Migrator::down(&postgres.admin, None)
        .await
        .expect("first down succeeds");
    Migrator::down(&postgres.admin, None)
        .await
        .expect("second down succeeds");
}

#[tokio::test]
async fn down_removes_loaded_rows_with_the_tables() {
    let postgres = started().await;
    run(&postgres.admin, &area(1, "A"))
        .await
        .expect("area inserts");
    roll_back_and_forward(&postgres.admin).await;
    assert_eq!(count(&postgres.admin, "area").await, 0);
}
