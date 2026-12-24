use std::collections::HashMap;

use pandu_infrastructure::config::{
    env_source::{EnvSource, EnvValue},
    error::Problem,
    reader::{Field, Reader},
};

fn source(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

fn number(raw: &str) -> Result<u16, &'static str> {
    raw.parse().map_err(|_| "must be a number")
}

#[test]
fn read_classifies_missing_blank_and_text() {
    let env = source(&[("BLANK", "  "), ("TEXT", "value")]);
    let mut reader = Reader::new(&env);

    assert!(matches!(reader.read("MISSING"), Some(Field::Absent)));
    assert!(matches!(reader.read("BLANK"), Some(Field::Blank)));
    assert!(matches!(reader.read("TEXT"), Some(Field::Text(text)) if text == "value"));
}

#[test]
fn read_does_not_trim_text_values() {
    let env = source(&[("PADDED", " value ")]);

    assert!(matches!(
        Reader::new(&env).read("PADDED"),
        Some(Field::Text(text)) if text == " value "
    ));
}

#[test]
fn read_reports_non_unicode_values_as_an_issue() {
    struct Broken;

    impl EnvSource for Broken {
        fn read(&self, _name: &str) -> EnvValue {
            EnvValue::NotUnicode
        }
    }
    let mut reader = Reader::new(&Broken);

    assert!(reader.read("ANY").is_none());
    assert_eq!(reader.into_error().issues()[0].problem, Problem::NotUnicode);
}

#[test]
fn required_parses_present_values() {
    let env = source(&[("PORT", "8080")]);

    assert_eq!(Reader::new(&env).required("PORT", number), Some(8080));
}

#[test]
fn required_records_missing_empty_and_invalid_values() {
    let env = source(&[("EMPTY", ""), ("BAD", "x")]);
    let mut reader = Reader::new(&env);

    assert!(reader.required("GONE", number).is_none());
    assert!(reader.required("EMPTY", number).is_none());
    assert!(reader.required("BAD", number).is_none());
    let problems: Vec<_> = reader
        .into_error()
        .issues()
        .iter()
        .map(|issue| issue.problem)
        .collect();

    assert_eq!(
        problems,
        [
            Problem::Missing,
            Problem::Empty,
            Problem::Invalid("must be a number")
        ]
    );
}

#[test]
fn defaulted_uses_the_default_only_when_absent() {
    let env = source(&[("PORT", "9000"), ("EMPTY", "")]);
    let mut reader = Reader::new(&env);

    assert_eq!(reader.defaulted("OTHER", 1, number), Some(1));
    assert_eq!(reader.defaulted("PORT", 1, number), Some(9000));
    assert_eq!(reader.defaulted("EMPTY", 1, number), None);
    assert_eq!(reader.into_error().issues().len(), 1);
}

#[test]
fn into_error_without_failures_has_no_issues() {
    let env = source(&[]);

    assert_eq!(Reader::new(&env).into_error().issues(), []);
}

#[test]
fn issues_keep_the_order_in_which_variables_were_read() {
    let env = source(&[]);
    let mut reader = Reader::new(&env);

    let _ = reader.required("SECOND_NAME", number);
    let _ = reader.required("FIRST_NAME", number);
    let names: Vec<_> = reader
        .into_error()
        .issues()
        .iter()
        .map(|issue| issue.variable)
        .collect();

    assert_eq!(names, ["SECOND_NAME", "FIRST_NAME"]);
}

#[test]
fn field_converts_to_a_secret_only_when_text_is_present() {
    assert!(Field::Absent.into_secret().is_none());
    assert!(Field::Blank.into_secret().is_none());
    assert_eq!(
        Field::Text("key".to_owned())
            .into_secret()
            .unwrap()
            .expose(),
        "key"
    );
}

#[test]
fn optional_values_are_none_when_absent_and_parsed_when_present() {
    let env = source(&[("PORT", "8080")]);
    let mut reader = Reader::new(&env);

    assert_eq!(reader.optional("PORT", number), Some(Some(8080)));
    assert_eq!(reader.optional("MISSING", number), Some(None));
    assert_eq!(reader.into_error().issues(), []);
}

#[test]
fn optional_values_report_blank_and_invalid_text() {
    let env = source(&[("BLANK", " "), ("BAD", "x")]);
    let mut reader = Reader::new(&env);

    assert_eq!(reader.optional("BLANK", number), None);
    assert_eq!(reader.optional("BAD", number), None);
    let problems: Vec<Problem> = reader
        .into_error()
        .issues()
        .iter()
        .map(|issue| issue.problem)
        .collect();
    assert_eq!(
        problems,
        [Problem::Empty, Problem::Invalid("must be a number")]
    );
}

#[test]
fn blankable_values_are_none_when_absent_or_blank_and_parsed_when_present() {
    let env = source(&[("PORT", "8080"), ("BLANK", "  "), ("EMPTY", "")]);
    let mut reader = Reader::new(&env);

    assert_eq!(reader.blankable("PORT", number), Some(Some(8080)));
    assert_eq!(reader.blankable("MISSING", number), Some(None));
    assert_eq!(reader.blankable("BLANK", number), Some(None));
    assert_eq!(reader.blankable("EMPTY", number), Some(None));
    assert_eq!(reader.into_error().issues(), []);
}

#[test]
fn blankable_values_still_report_invalid_text() {
    let env = source(&[("BAD", "x")]);
    let mut reader = Reader::new(&env);

    assert_eq!(reader.blankable("BAD", number), None);
    let issues = reader.into_error();
    assert_eq!(issues.issues().len(), 1);
    assert_eq!(
        issues.issues()[0].problem,
        Problem::Invalid("must be a number")
    );
}
