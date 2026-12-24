use std::time::Duration;

use sea_orm::{ConnectOptions, Database, DatabaseConnection};

use crate::error::BootstrapError;

const MAX_CONNECTIONS: u32 = 2;
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

pub async fn connect(
    url: &str,
    connect_timeout: Duration,
) -> Result<DatabaseConnection, BootstrapError> {
    let options = ConnectOptions::new(url)
        .max_connections(MAX_CONNECTIONS)
        .connect_timeout(connect_timeout)
        .sqlx_logging(false)
        .to_owned();
    Ok(Database::connect(options).await?)
}
