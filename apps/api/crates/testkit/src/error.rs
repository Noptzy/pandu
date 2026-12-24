use sea_orm::DbErr;
use testcontainers_modules::testcontainers::TestcontainersError;

#[derive(Debug, thiserror::Error)]
pub enum TestkitError {
    #[error("container error: {0}")]
    Container(#[from] TestcontainersError),
    #[error("database error: {0}")]
    Database(#[from] DbErr),
}
