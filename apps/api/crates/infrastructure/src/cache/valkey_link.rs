use std::time::Duration;

use fred::prelude::{Builder, Client, ClientLike, Config, Error as ValkeyError, ReconnectPolicy};
use pandu_domain::StorageError;
use tokio::time::timeout;

pub const COMMAND_TIMEOUT: Duration = Duration::from_millis(500);
pub const MAX_BUFFERED_COMMANDS: usize = 1_024;
const CONNECT_ATTEMPT_TIMEOUT: Duration = Duration::from_secs(2);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const RECONNECT_MIN_DELAY_MILLIS: u32 = 100;
const RECONNECT_MAX_DELAY_MILLIS: u32 = 5_000;
const RECONNECT_BASE: u32 = 2;
const UNLIMITED_ATTEMPTS: u32 = 0;
const MIN_TTL_MILLIS: i64 = 1;

#[must_use]
pub fn millis(duration: Duration) -> i64 {
    i64::try_from(duration.as_millis())
        .unwrap_or(i64::MAX)
        .max(MIN_TTL_MILLIS)
}

pub fn unavailable(error: &ValkeyError) -> StorageError {
    tracing::warn!(error = %error, "valkey command failed");
    StorageError::Unavailable
}

pub async fn bounded<T>(
    command: impl Future<Output = Result<T, ValkeyError>>,
) -> Result<T, StorageError> {
    let Ok(result) = timeout(COMMAND_TIMEOUT, command).await else {
        tracing::warn!("valkey command timed out");
        return Err(StorageError::Unavailable);
    };
    result.map_err(|error| unavailable(&error))
}

pub async fn ping(client: &Client) -> Result<(), StorageError> {
    bounded(client.ping::<()>(None)).await
}

pub async fn connect_client(url: &str) -> Result<Client, StorageError> {
    let config = Config::from_url(url).map_err(|error| unavailable(&error))?;
    let mut builder = Builder::from_config(config);
    builder
        .set_policy(ReconnectPolicy::new_exponential(
            UNLIMITED_ATTEMPTS,
            RECONNECT_MIN_DELAY_MILLIS,
            RECONNECT_MAX_DELAY_MILLIS,
            RECONNECT_BASE,
        ))
        .with_connection_config(|connection| {
            connection.connection_timeout = CONNECT_ATTEMPT_TIMEOUT;
            connection.max_command_attempts = 1;
            connection.max_command_buffer_len = MAX_BUFFERED_COMMANDS;
        })
        .with_performance_config(|performance| {
            performance.default_command_timeout = COMMAND_TIMEOUT;
        });
    let client = builder.build().map_err(|error| unavailable(&error))?;
    let connection = client.connect();
    let ready = timeout(CONNECT_TIMEOUT, client.wait_for_connect()).await;
    if !matches!(ready, Ok(Ok(()))) {
        connection.abort();
        tracing::warn!("valkey could not connect");
        return Err(StorageError::Unavailable);
    }
    Ok(client)
}
