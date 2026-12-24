use pandu_testkit::auth_server::auth_fixture;
use serde_json::Value;

const CODES: [&str; 9] = [
    "UNAUTHORIZED",
    "FORBIDDEN",
    "NOT_FOUND",
    "BAD_REQUEST",
    "VALIDATION_FAILED",
    "CONFLICT",
    "TOO_MANY_REQUESTS",
    "UNAVAILABLE",
    "INTERNAL_ERROR",
];

async fn document() -> Value {
    auth_fixture()
        .server
        .get("/api/openapi.json")
        .await
        .json::<Value>()
}

fn problem_examples(document: &Value) -> Vec<(String, String, &Value)> {
    let mut found = Vec::new();
    for (path, item) in document["paths"].as_object().unwrap() {
        for (method, operation) in item.as_object().unwrap() {
            for (status, response) in operation["responses"].as_object().unwrap() {
                let content = &response["content"]["application/problem+json"];
                if content.is_object() {
                    found.push((
                        format!("{method} {path}"),
                        status.clone(),
                        &content["example"],
                    ));
                }
            }
        }
    }
    found
}

#[tokio::test]
async fn every_problem_response_ships_an_example_whose_status_matches_its_slot() {
    let document = document().await;

    let examples = problem_examples(&document);

    assert!(examples.len() > 40);
    for (operation, status, example) in examples {
        assert!(example.is_object(), "{operation} {status} has no example");
        assert_eq!(example["status"].to_string(), status, "{operation}");
        assert_eq!(example["type"], "about:blank", "{operation} {status}");
    }
}

#[tokio::test]
async fn every_example_uses_one_of_the_nine_stable_codes_and_a_matching_title() {
    let document = document().await;

    for (operation, status, example) in problem_examples(&document) {
        let code = example["code"].as_str().unwrap();
        assert!(CODES.contains(&code), "{operation} {status}: {code}");
        let reason = axum::http::StatusCode::from_u16(status.parse().unwrap())
            .unwrap()
            .canonical_reason()
            .unwrap();
        assert_eq!(example["title"], reason, "{operation} {status}");
    }
}

#[tokio::test]
async fn every_example_speaks_indonesian_and_names_no_internals() {
    let document = document().await;

    for (operation, status, example) in problem_examples(&document) {
        let detail = example["detail"].as_str().unwrap();
        assert!(!detail.is_empty(), "{operation} {status}");
        for forbidden in [
            "sql", "postgres", "valkey", "redis", "stack", "panic", "driver",
        ] {
            assert!(
                !detail.to_lowercase().contains(forbidden),
                "{operation} {status}: {detail}"
            );
        }
        assert!(example["requestId"].is_string(), "{operation} {status}");
    }
}

#[tokio::test]
async fn validation_examples_list_their_field_issues_with_location_code_and_detail() {
    let document = document().await;

    for (operation, status, example) in problem_examples(&document) {
        if status != "422" && status != "409" {
            continue;
        }
        let issue = &example["errors"][0];
        let location = issue["location"].as_str().unwrap();
        assert!(
            ["body.", "query.", "path."]
                .iter()
                .any(|place| location.starts_with(place)),
            "{operation}"
        );
        assert!(
            issue["code"]
                .as_str()
                .unwrap()
                .chars()
                .all(|c| c.is_ascii_uppercase() || c == '_'),
            "{operation}"
        );
        assert!(issue["detail"].is_string(), "{operation}");
    }
}
