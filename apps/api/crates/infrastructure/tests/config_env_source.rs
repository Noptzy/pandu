use std::collections::HashMap;

use pandu_infrastructure::config::env_source::{EnvSource, EnvValue, ProcessEnv};

fn map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn map_source_reports_a_missing_name() {
    assert_eq!(map(&[]).read("DATABASE_URL"), EnvValue::Missing);
}

#[test]
fn map_source_returns_the_text_of_a_present_name() {
    let source = map(&[("DATABASE_URL", "postgres://host/db")]);

    assert_eq!(
        source.read("DATABASE_URL"),
        EnvValue::Text("postgres://host/db".to_owned())
    );
}

#[test]
fn map_source_keeps_an_empty_value_as_empty_text() {
    let source = map(&[("DATABASE_URL", "")]);

    assert_eq!(source.read("DATABASE_URL"), EnvValue::Text(String::new()));
}

#[test]
fn map_source_names_are_case_sensitive() {
    let source = map(&[("DATABASE_URL", "x")]);

    assert_eq!(source.read("database_url"), EnvValue::Missing);
}

#[test]
fn map_source_does_not_trim_values() {
    let source = map(&[("RUST_LOG", " info ")]);

    assert_eq!(source.read("RUST_LOG"), EnvValue::Text(" info ".to_owned()));
}

#[test]
fn process_source_reports_an_unset_name_as_missing() {
    assert_eq!(
        ProcessEnv.read("PANDU_TEST_NAME_THAT_IS_NEVER_SET"),
        EnvValue::Missing
    );
}

#[test]
fn process_source_returns_the_text_of_a_set_name() {
    let expected = std::env::var("PATH").unwrap();

    assert_eq!(ProcessEnv.read("PATH"), EnvValue::Text(expected));
}
