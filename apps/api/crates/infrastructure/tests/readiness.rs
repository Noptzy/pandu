#![cfg(feature = "integration")]

use std::time::{Duration, Instant};

use pandu_application::ReadinessProbe;
use pandu_domain::StorageError;
use pandu_infrastructure::cache::valkey_link::connect_client;
use pandu_infrastructure::db::connection::connect;
use pandu_infrastructure::readiness::Dependencies;
use pandu_testkit::{TestPostgres, TestValkey, start_postgres, start_valkey};
use sea_orm::DatabaseConnection;

const GIVE_UP_WITHIN: Duration = Duration::from_secs(8);

async fn stack() -> (TestPostgres, TestValkey, DatabaseConnection, Dependencies) {
    let postgres = start_postgres().await.expect("postgres starts");
    let valkey = start_valkey().await.expect("valkey starts");
    let database = connect(&postgres.url).await.expect("database connects");
    let client = connect_client(&valkey.url).await.expect("valkey connects");
    let dependencies = Dependencies::new(database.clone(), client);
    (postgres, valkey, database, dependencies)
}

#[tokio::test]
async fn both_answering_is_ready() {
    let (_postgres, _valkey, _database, dependencies) = stack().await;

    assert_eq!(dependencies.ready().await, Ok(()));
}

#[tokio::test]
async fn a_stopped_valkey_is_not_ready() {
    let (_postgres, valkey, _database, dependencies) = stack().await;
    valkey.stop().await.expect("valkey stops");
    let started = Instant::now();

    assert_eq!(dependencies.ready().await, Err(StorageError::Unavailable));
    assert!(started.elapsed() < GIVE_UP_WITHIN);
}

#[tokio::test]
async fn a_closed_database_is_not_ready() {
    let (_postgres, _valkey, database, dependencies) = stack().await;
    database.close().await.expect("pool closes");

    assert_eq!(dependencies.ready().await, Err(StorageError::Unavailable));
}
