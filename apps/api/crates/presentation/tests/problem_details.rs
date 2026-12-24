use pandu_presentation::problem::{ErrorCode, FieldIssue, ProblemDetails};
use serde_json::{Value, json};

fn problem(request_id: Option<&str>, errors: Vec<FieldIssue>) -> ProblemDetails {
    ProblemDetails {
        problem_type: "about:blank",
        title: "Unprocessable Entity".to_owned(),
        status: 422,
        detail: "Ada yang kurang.".to_owned(),
        code: ErrorCode::ValidationFailed,
        request_id: request_id.map(str::to_owned),
        errors,
    }
}

fn to_value(problem: &ProblemDetails) -> Value {
    serde_json::to_value(problem).expect("serializes")
}

#[test]
fn the_type_member_is_named_type_and_the_request_id_is_camel_case() {
    let value = to_value(&problem(Some("abc"), vec![]));

    assert_eq!(value["type"], "about:blank");
    assert_eq!(value["requestId"], "abc");
    assert!(value.get("problem_type").is_none() && value.get("request_id").is_none());
}

#[test]
fn an_absent_request_id_and_empty_errors_are_left_out() {
    let value = to_value(&problem(None, vec![]));

    assert_eq!(
        value,
        json!({
            "type": "about:blank",
            "title": "Unprocessable Entity",
            "status": 422,
            "detail": "Ada yang kurang.",
            "code": "VALIDATION_FAILED"
        })
    );
}

#[test]
fn field_issues_keep_location_code_and_detail() {
    let issue = FieldIssue::new("query.ids", "AREA_COUNT", "Pilih 2 sampai 3 area.");
    let value = to_value(&problem(None, vec![issue]));

    assert_eq!(
        value["errors"],
        json!([{
            "location": "query.ids",
            "code": "AREA_COUNT",
            "detail": "Pilih 2 sampai 3 area."
        }])
    );
}

#[test]
fn every_error_code_is_screaming_snake_case() {
    let codes: Vec<Value> = [
        ErrorCode::NotFound,
        ErrorCode::BadRequest,
        ErrorCode::ValidationFailed,
        ErrorCode::Unavailable,
        ErrorCode::InternalError,
    ]
    .iter()
    .map(|code| serde_json::to_value(code).expect("serializes"))
    .collect();

    assert_eq!(
        codes,
        [
            "NOT_FOUND",
            "BAD_REQUEST",
            "VALIDATION_FAILED",
            "UNAVAILABLE",
            "INTERNAL_ERROR"
        ]
    );
}

#[test]
fn texts_with_quotes_newlines_and_emoji_stay_valid_json() {
    let mut details = problem(None, vec![]);
    details.detail = "baris \"satu\"\nbaris dua 🚀 \\".to_owned();

    let text = serde_json::to_string(&details).expect("serializes");

    let back: Value = serde_json::from_str(&text).expect("parses back");
    assert_eq!(back["detail"], "baris \"satu\"\nbaris dua 🚀 \\");
}

#[test]
fn the_content_type_constant_is_problem_json() {
    assert_eq!(
        pandu_presentation::problem::PROBLEM_CONTENT_TYPE,
        "application/problem+json"
    );
}
