#![cfg(feature = "integration")]

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use pandu_infrastructure::db::entities::area;
use pandu_infrastructure::db::in_tx::{MAX_RETRIES, Transient, in_tx};
use pandu_testkit::{TestPostgres, start_postgres};
use sea_orm::ActiveValue::Set;
use sea_orm::{
    ConnectionTrait, DatabaseTransaction, DbErr, EntityTrait, PaginatorTrait, TransactionTrait,
};

const SERIALIZATION_FAILURE: &str = "40001";
const DEADLOCK: &str = "40P01";
const CHECK_VIOLATION: &str = "23514";

async fn postgres() -> TestPostgres {
    start_postgres().await.expect("postgres container starts")
}

async fn raise(transaction: &DatabaseTransaction, code: &str) -> Result<(), DbErr> {
    let sql = format!("DO $$ BEGIN RAISE EXCEPTION USING ERRCODE = '{code}'; END $$");
    transaction.execute_unprepared(&sql).await.map(|_| ())
}

async fn insert_area(transaction: &DatabaseTransaction) -> Result<(), DbErr> {
    let row = area::ActiveModel {
        id: Set(1),
        name: Set("Coblong".to_owned()),
        population: Set(1),
        area_m2: Set(1),
        count_cafe: Set(0),
        count_restaurant: Set(0),
        count_snack: Set(0),
        geometry: Set(serde_json::json!({"type": "Polygon", "coordinates": []})),
        ..Default::default()
    };
    area::Entity::insert(row)
        .exec_without_returning(transaction)
        .await
        .map(|_| ())
}

async fn stored(postgres: &TestPostgres) -> u64 {
    area::Entity::find()
        .count(&postgres.connection)
        .await
        .unwrap()
}

async fn failing(postgres: &TestPostgres, code: &str, failures: u32) -> (Result<(), DbErr>, u32) {
    let attempts = AtomicU32::new(0);
    let counted = &attempts;
    let outcome = in_tx(&postgres.connection, |tx| async move {
        insert_area(&tx).await?;
        if counted.fetch_add(1, Ordering::SeqCst) < failures {
            raise(&tx, code).await?;
        }
        Ok(())
    })
    .await;
    (outcome, attempts.into_inner())
}

#[tokio::test]
async fn work_that_conflicts_twice_is_stored_once_on_the_third_try() {
    let postgres = postgres().await;

    let (outcome, attempts) = failing(&postgres, SERIALIZATION_FAILURE, 2).await;

    assert!(outcome.is_ok());
    assert_eq!(attempts, 3);
    assert_eq!(stored(&postgres).await, 1);
}

#[tokio::test]
async fn work_that_always_deadlocks_stops_after_the_last_retry_and_stores_nothing() {
    let postgres = postgres().await;

    let (outcome, attempts) = failing(&postgres, DEADLOCK, u32::MAX).await;

    assert!(outcome.unwrap_err().is_transient());
    assert_eq!(attempts, MAX_RETRIES + 1);
    assert_eq!(stored(&postgres).await, 0);
}

#[tokio::test]
async fn any_other_error_is_never_retried_and_stores_nothing() {
    let postgres = postgres().await;

    let (outcome, attempts) = failing(&postgres, CHECK_VIOLATION, 1).await;

    assert!(!outcome.unwrap_err().is_transient());
    assert_eq!(attempts, 1);
    assert_eq!(stored(&postgres).await, 0);
}

#[tokio::test]
async fn a_transaction_kept_beyond_its_work_is_an_error_and_stores_nothing() {
    let postgres = postgres().await;
    let kept: Arc<std::sync::Mutex<Vec<Arc<DatabaseTransaction>>>> = Arc::default();
    let keeper = &kept;

    let outcome = in_tx(&postgres.connection, |tx| async move {
        insert_area(&tx).await?;
        keeper.lock().unwrap().push(tx);
        Ok::<_, DbErr>(())
    })
    .await;

    assert!(matches!(outcome, Err(DbErr::Custom(_))));
    kept.lock().unwrap().clear();
    let probe = postgres.connection.begin().await.unwrap();
    probe.rollback().await.unwrap();
    assert_eq!(stored(&postgres).await, 0);
}
