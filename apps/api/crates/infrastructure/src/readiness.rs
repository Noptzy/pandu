use fred::prelude::Client;
use pandu_application::{ReadinessProbe, ServiceFuture};
use pandu_domain::StorageError;
use sea_orm::DatabaseConnection;

use crate::cache::valkey_link;
use crate::db::connection;

#[derive(Clone)]
pub struct Dependencies {
    database: DatabaseConnection,
    valkey: Client,
}

impl Dependencies {
    #[must_use]
    pub const fn new(database: DatabaseConnection, valkey: Client) -> Self {
        Self { database, valkey }
    }
}

impl ReadinessProbe for Dependencies {
    fn ready(&self) -> ServiceFuture<'_, (), StorageError> {
        Box::pin(async move {
            tokio::try_join!(
                connection::ping(&self.database),
                valkey_link::ping(&self.valkey)
            )?;
            Ok(())
        })
    }
}
