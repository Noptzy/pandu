use std::path::PathBuf;

use pandu_bootstrap::config::{
    DATABASE_URL_ENV, DEFAULT_SEED_DIR, parse_database_url, parse_seed_dir,
};
use pandu_bootstrap::error::BootstrapError;

#[test]
fn accepts_a_database_url() {
    let url = parse_database_url(Some("postgres://u:p@host/db".to_owned()));
    assert_eq!(url.expect("url is accepted"), "postgres://u:p@host/db");
}

#[test]
fn trims_surrounding_whitespace() {
    let url = parse_database_url(Some("  postgres://host/db \n".to_owned()));
    assert_eq!(url.expect("url is accepted"), "postgres://host/db");
}

#[test]
fn rejects_a_missing_value() {
    let error = parse_database_url(None).expect_err("missing value is rejected");
    assert!(matches!(error, BootstrapError::MissingEnv(name) if name == DATABASE_URL_ENV));
}

#[test]
fn rejects_an_empty_value() {
    assert!(parse_database_url(Some(String::new())).is_err());
}

#[test]
fn rejects_a_blank_value() {
    assert!(parse_database_url(Some(" \t\n".to_owned())).is_err());
}

#[test]
fn seed_dir_defaults_to_the_bootstrap_seed_folder() {
    assert_eq!(parse_seed_dir(None), PathBuf::from(DEFAULT_SEED_DIR));
    assert_eq!(DEFAULT_SEED_DIR, "crates/bootstrap/seed");
}

#[test]
fn seed_dir_uses_the_given_value() {
    assert_eq!(
        parse_seed_dir(Some("/app/seed".to_owned())),
        PathBuf::from("/app/seed")
    );
}

#[test]
fn seed_dir_trims_surrounding_whitespace() {
    assert_eq!(
        parse_seed_dir(Some("  /app/seed \n".to_owned())),
        PathBuf::from("/app/seed")
    );
}

#[test]
fn seed_dir_falls_back_when_empty_or_blank() {
    assert_eq!(
        parse_seed_dir(Some(String::new())),
        PathBuf::from(DEFAULT_SEED_DIR)
    );
    assert_eq!(
        parse_seed_dir(Some(" \t".to_owned())),
        PathBuf::from(DEFAULT_SEED_DIR)
    );
}
