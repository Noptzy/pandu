use std::path::PathBuf;

use super::{
    env_source::{EnvSource, ProcessEnv},
    error::ConfigError,
    parse,
    reader::Reader,
    secret::Secret,
    variables::{DATABASE_URL, SEED_DIR},
};

pub const DEFAULT_SEED_DIR: &str = "crates/bootstrap/seed";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootstrapConfig {
    pub database_url: Secret,
    pub seed_dir: PathBuf,
}

impl BootstrapConfig {
    pub fn from_process_env() -> Result<Self, ConfigError> {
        validate_bootstrap_env(&ProcessEnv)
    }
}

pub fn validate_bootstrap_env(source: &dyn EnvSource) -> Result<BootstrapConfig, ConfigError> {
    let mut reader = Reader::new(source);
    let database_url = reader.required(DATABASE_URL, parse::database_url);
    let seed_dir = reader.defaulted(SEED_DIR, PathBuf::from(DEFAULT_SEED_DIR), parse::directory);

    let (Some(database_url), Some(seed_dir)) = (database_url, seed_dir) else {
        return Err(reader.into_error());
    };
    Ok(BootstrapConfig {
        database_url,
        seed_dir,
    })
}
