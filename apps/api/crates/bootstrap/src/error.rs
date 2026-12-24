use sea_orm::DbErr;

#[derive(Debug, thiserror::Error)]
pub enum BootstrapError {
    #[error("environment variable {0} is not set or empty")]
    MissingEnv(&'static str),
    #[error("database error: {0}")]
    Database(#[from] DbErr),
    #[error("seed file {file}: {reason}")]
    Seed { file: String, reason: String },
}

impl BootstrapError {
    pub fn seed(file: &str, reason: impl Into<String>) -> Self {
        Self::Seed {
            file: file.to_owned(),
            reason: reason.into(),
        }
    }
}
