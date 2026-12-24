use pandu_infrastructure::config::{
    ConfigError,
    error::{ConfigIssue, Problem},
};

fn issue(variable: &'static str, problem: Problem) -> ConfigIssue {
    ConfigIssue { variable, problem }
}

#[test]
fn problems_read_as_plain_sentences() {
    assert_eq!(Problem::Missing.to_string(), "is missing");
    assert_eq!(Problem::Empty.to_string(), "is empty");
    assert_eq!(Problem::NotUnicode.to_string(), "is not valid unicode");
    assert_eq!(
        Problem::Invalid("must be true or false").to_string(),
        "must be true or false"
    );
}

#[test]
fn issue_names_the_variable_before_the_problem() {
    assert_eq!(
        issue("DATABASE_URL", Problem::Missing).to_string(),
        "DATABASE_URL is missing"
    );
}

#[test]
fn single_issue_is_listed_under_the_heading() {
    let error = ConfigError::new(vec![issue("VALKEY_URL", Problem::Empty)]);

    assert_eq!(
        error.to_string(),
        "invalid environment:\n  - VALKEY_URL is empty"
    );
}

#[test]
fn every_issue_is_listed_in_the_order_given() {
    let error = ConfigError::new(vec![
        issue("DATABASE_URL", Problem::Missing),
        issue(
            "PANDU_API_ADDR",
            Problem::Invalid("must look like 127.0.0.1:8080"),
        ),
        issue("SMTP_URL", Problem::Empty),
    ]);

    assert_eq!(
        error.to_string(),
        "invalid environment:\n  - DATABASE_URL is missing\n  - PANDU_API_ADDR must look like 127.0.0.1:8080\n  - SMTP_URL is empty"
    );
}

#[test]
fn issues_accessor_returns_what_was_given() {
    let issues = vec![issue("EMAIL_FROM", Problem::Missing)];
    let error = ConfigError::new(issues.clone());

    assert_eq!(error.issues(), issues.as_slice());
}

#[test]
fn error_without_issues_still_prints_the_heading() {
    assert_eq!(
        ConfigError::new(Vec::new()).to_string(),
        "invalid environment:"
    );
}

#[test]
fn error_is_a_std_error() {
    let boxed: Box<dyn std::error::Error> =
        Box::new(ConfigError::new(vec![issue("RUST_LOG", Problem::Empty)]));

    assert!(boxed.to_string().contains("RUST_LOG"));
}
