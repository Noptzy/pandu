mod common;

use std::{collections::HashMap, path::PathBuf};

use common::{env_with, valid_env};
use pandu_infrastructure::config::{
    BootstrapConfig,
    bootstrap_config::{DEFAULT_SEED_DIR, validate_bootstrap_env},
};

fn env(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

const DATABASE: (&str, &str) = (
    "DATABASE_URL",
    "postgres://pandu:db-secret@127.0.0.1:5432/pandu",
);

#[test]
fn reads_the_database_url_and_seed_directory() {
    let config =
        validate_bootstrap_env(&env(&[DATABASE, ("PANDU_SEED_DIR", "data/seed")])).unwrap();

    assert_eq!(config.database_url.expose(), DATABASE.1);
    assert_eq!(config.seed_dir, PathBuf::from("data/seed"));
}

#[test]
fn seed_directory_defaults_when_the_variable_is_absent() {
    let config = validate_bootstrap_env(&env(&[DATABASE])).unwrap();

    assert_eq!(config.seed_dir, PathBuf::from(DEFAULT_SEED_DIR));
    assert_eq!(DEFAULT_SEED_DIR, "crates/bootstrap/seed");
}

#[test]
fn works_from_the_full_api_environment_too() {
    let config = validate_bootstrap_env(&valid_env()).unwrap();

    assert_eq!(config.seed_dir, PathBuf::from("crates/bootstrap/seed"));
}

#[test]
fn missing_database_url_is_reported_by_name() {
    let error = validate_bootstrap_env(&env(&[])).unwrap_err();

    assert_eq!(error.issues().len(), 1);
    assert!(error.to_string().contains("DATABASE_URL is missing"));
}

#[test]
fn malformed_database_url_and_empty_seed_directory_are_reported_together() {
    let mut broken = env_with("DATABASE_URL", "mysql://root:leaky@host/db");
    broken.insert("PANDU_SEED_DIR".to_owned(), "  ".to_owned());
    let error = validate_bootstrap_env(&broken).unwrap_err();
    let message = error.to_string();

    assert_eq!(error.issues().len(), 2);
    assert!(message.contains("DATABASE_URL"));
    assert!(message.contains("PANDU_SEED_DIR is empty"));
    assert!(!message.contains("leaky"));
}

#[test]
fn other_api_variables_are_not_required() {
    assert!(validate_bootstrap_env(&env(&[DATABASE])).is_ok());
}

#[test]
fn debug_output_hides_the_database_credentials() {
    let config: BootstrapConfig = validate_bootstrap_env(&env(&[DATABASE])).unwrap();

    assert!(!format!("{config:?}").contains("db-secret"));
}
