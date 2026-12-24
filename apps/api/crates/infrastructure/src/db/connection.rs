use std::time::Duration;

use pandu_domain::StorageError;
use sea_orm::{ConnectOptions, Database, DatabaseConnection};

use super::map_db_err::map_db_err;

pub const DEFAULT_MAX_CONNECTIONS: u32 = 5;
pub const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);
const IDLE_TIMEOUT: Duration = Duration::from_mins(5);
const MAX_LIFETIME: Duration = Duration::from_mins(30);
const STATEMENT_TIMEOUT_MILLIS: u32 = 5_000;

pub async fn connect(url: &str) -> Result<DatabaseConnection, StorageError> {
    connect_with(url, DEFAULT_MAX_CONNECTIONS).await
}

pub async fn connect_with(
    url: &str,
    max_connections: u32,
) -> Result<DatabaseConnection, StorageError> {
    let options = ConnectOptions::new(url)
        .max_connections(max_connections)
        .acquire_timeout(ACQUIRE_TIMEOUT)
        .idle_timeout(IDLE_TIMEOUT)
        .max_lifetime(MAX_LIFETIME)
        .sqlx_logging(false)
        .map_sqlx_postgres_opts(|connection| {
            connection.options([("statement_timeout", STATEMENT_TIMEOUT_MILLIS)])
        })
        .to_owned();
    Database::connect(options)
        .await
        .map_err(|error| map_db_err(&error))
}

pub async fn ping(connection: &DatabaseConnection) -> Result<(), StorageError> {
    connection.ping().await.map_err(|error| map_db_err(&error))
}
