use pandu_bootstrap::error::BootstrapError;
use sea_orm::DbErr;

#[test]
fn missing_env_message_names_the_variable() {
    let message = BootstrapError::MissingEnv("DATABASE_URL").to_string();
    assert!(message.contains("DATABASE_URL"));
}

#[test]
fn database_error_message_keeps_the_cause() {
    let message = BootstrapError::from(DbErr::Custom("boom".to_owned())).to_string();
    assert!(message.contains("boom"));
}

#[test]
fn seed_error_message_names_the_file_and_the_reason() {
    let message = BootstrapError::seed("area-facts.json", "missing field `name`").to_string();
    assert!(message.contains("area-facts.json"));
    assert!(message.contains("missing field `name`"));
}
