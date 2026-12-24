use pandu_bootstrap::error::BootstrapError;
use pandu_bootstrap::seed_raw::{Counts, parse_json};

fn message(result: Result<Counts, BootstrapError>) -> String {
    result.expect_err("input is rejected").to_string()
}

#[test]
fn parses_a_valid_document() {
    let counts: Counts =
        parse_json("counts.json", r#"{"cafe":1,"restaurant":2,"snack":3}"#).expect("valid");
    assert_eq!((counts.cafe, counts.restaurant, counts.snack), (1, 2, 3));
}

#[test]
fn names_the_file_for_malformed_json() {
    let text = message(parse_json("counts.json", r#"{"cafe":1,"#));
    assert!(text.contains("counts.json"), "{text}");
}

#[test]
fn rejects_an_empty_document() {
    let text = message(parse_json("counts.json", ""));
    assert!(text.contains("counts.json"), "{text}");
}

#[test]
fn rejects_trailing_content() {
    let text = message(parse_json(
        "counts.json",
        r#"{"cafe":1,"restaurant":2,"snack":3} extra"#,
    ));
    assert!(text.contains("counts.json"), "{text}");
}

#[test]
fn names_the_missing_field() {
    let text = message(parse_json("counts.json", r#"{"cafe":1,"restaurant":2}"#));
    assert!(text.contains("counts.json"), "{text}");
    assert!(text.contains("snack"), "{text}");
}

#[test]
fn names_the_field_with_the_wrong_type() {
    let text = message(parse_json(
        "counts.json",
        r#"{"cafe":1,"restaurant":"dua","snack":3}"#,
    ));
    assert!(text.contains("counts.json"), "{text}");
    assert!(text.contains("restaurant"), "{text}");
}

#[test]
fn rejects_a_value_outside_the_integer_range() {
    let text = message(parse_json(
        "counts.json",
        r#"{"cafe":99999999999,"restaurant":2,"snack":3}"#,
    ));
    assert!(text.contains("cafe"), "{text}");
}
