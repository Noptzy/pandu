use std::sync::Arc;

use pandu_infrastructure::config::AppConfig;
use pandu_presentation::{AppState, WebSettings};
use thiserror::Error;

use crate::adapters::Adapters;
use crate::use_case_wiring::use_cases;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum WiringError {
    #[error("cannot reach postgres at {0}")]
    Database(String),
    #[error("cannot reach valkey at {0}")]
    Valkey(String),
    #[error("cannot start the password hasher")]
    Hasher,
    #[error("cannot set up the model client")]
    Model,
}

pub async fn build_state(config: &AppConfig) -> Result<AppState, WiringError> {
    let adapters = Adapters::connect(config).await?;
    Ok(AppState::new(
        WebSettings {
            expose_docs: config.expose_docs,
            public_origin: config.public_origin.clone(),
            cookie_secure: config.cookie_secure,
        },
        use_cases(&adapters),
        Arc::new(adapters.dependencies),
    ))
}
