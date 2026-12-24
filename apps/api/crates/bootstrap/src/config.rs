use std::path::PathBuf;

use crate::error::BootstrapError;

pub const DATABASE_URL_ENV: &str = "DATABASE_URL";
pub const SEED_DIR_ENV: &str = "PANDU_SEED_DIR";
pub const DEFAULT_SEED_DIR: &str = "crates/bootstrap/seed";

pub fn database_url() -> Result<String, BootstrapError> {
    parse_database_url(std::env::var(DATABASE_URL_ENV).ok())
}

pub fn parse_database_url(raw: Option<String>) -> Result<String, BootstrapError> {
    raw.map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .ok_or(BootstrapError::MissingEnv(DATABASE_URL_ENV))
}

#[must_use]
pub fn seed_dir() -> PathBuf {
    parse_seed_dir(std::env::var(SEED_DIR_ENV).ok())
}

#[must_use]
pub fn parse_seed_dir(raw: Option<String>) -> PathBuf {
    raw.map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .map_or_else(|| PathBuf::from(DEFAULT_SEED_DIR), PathBuf::from)
}
