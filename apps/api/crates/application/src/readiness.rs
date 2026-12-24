use pandu_domain::StorageError;

use crate::service_future::ServiceFuture;

pub trait ReadinessProbe: Send + Sync {
    fn ready(&self) -> ServiceFuture<'_, (), StorageError>;
}
