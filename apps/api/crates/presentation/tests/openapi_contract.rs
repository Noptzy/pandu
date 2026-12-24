#[path = "common/fixture.rs"]
mod fixture;

use std::collections::BTreeSet;

use fixture::fixture;
use serde_json::Value;

async fn document() -> Value {
    let response = fixture(true).0.get("/api/openapi.json").await;
    response.assert_status_ok();
    response.json::<Value>()
}

fn operations(document: &Value) -> Vec<(String, String, &Value)> {
    let mut found = Vec::new();
    for (path, item) in document["paths"].as_object().unwrap() {
        for (method, operation) in item.as_object().unwrap() {
            found.push((method.clone(), path.clone(), operation));
        }
    }
    found
}

fn references(value: &Value, found: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                match (key.as_str(), inner) {
                    ("$ref", Value::String(target)) => {
                        found.insert(target.clone());
                    }
                    _ => references(inner, found),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| references(item, found)),
        _ => {}
    }
}

#[tokio::test]
async fn every_reference_in_the_document_points_at_a_declared_schema() {
    let document = document().await;
    let mut found = BTreeSet::new();
    references(&document, &mut found);

    assert!(found.len() > 10);
    for target in found {
        let name = target.strip_prefix("#/components/schemas/").expect(&target);
        assert!(
            document["components"]["schemas"][name].is_object(),
            "{target}"
        );
    }
}

#[tokio::test]
async fn every_tag_used_by_an_operation_is_declared_with_a_description() {
    let document = document().await;

    let declared: BTreeSet<&str> = document["tags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tag| {
            assert_ne!(tag["description"].as_str().unwrap(), "");
            tag["name"].as_str().unwrap()
        })
        .collect();
    for (_, path, operation) in operations(&document) {
        let tag = operation["tags"][0].as_str().unwrap();
        assert!(declared.contains(tag), "{path}");
    }
}

#[tokio::test]
async fn the_area_and_map_operations_describe_their_errors_as_problem_json() {
    let document = document().await;

    for (_, path, operation) in operations(&document) {
        if path == "/health" {
            continue;
        }
        for status in ["500", "503"] {
            let content = &operation["responses"][status]["content"];
            assert_eq!(
                content["application/problem+json"]["schema"]["$ref"],
                "#/components/schemas/ProblemDetails",
                "{path} {status}"
            );
        }
    }
}

#[tokio::test]
async fn operations_with_input_declare_422_and_those_with_an_id_declare_404() {
    let document = document().await;

    for path in ["/areas", "/areas/{id}", "/areas/compare"] {
        assert!(
            document["paths"][path]["get"]["responses"]["422"].is_object(),
            "{path}"
        );
    }
    for path in ["/areas/{id}", "/areas/compare"] {
        assert!(
            document["paths"][path]["get"]["responses"]["404"].is_object(),
            "{path}"
        );
    }
    assert!(document["paths"]["/areas"]["get"]["responses"]["404"].is_null());
}

#[tokio::test]
async fn the_profile_parameter_is_required_and_limited_to_the_two_profiles() {
    let document = document().await;

    for path in ["/areas", "/areas/{id}", "/areas/compare"] {
        let parameters = document["paths"][path]["get"]["parameters"]
            .as_array()
            .unwrap();
        let profile = parameters
            .iter()
            .find(|parameter| parameter["name"] == "profile")
            .unwrap();
        assert_eq!(profile["required"], true, "{path}");
        assert_eq!(profile["in"], "query", "{path}");
    }
    let choices = &document["components"]["schemas"]["ProfileCode"]["enum"];
    assert_eq!(choices, &serde_json::json!(["coffee", "eatery"]));
}

#[tokio::test]
async fn the_map_documents_describe_the_etag_cache_and_the_304() {
    let document = document().await;

    for path in ["/map/points", "/map/areas"] {
        let responses = &document["paths"][path]["get"]["responses"];
        assert!(responses["200"]["headers"]["ETag"].is_object(), "{path}");
        assert_eq!(
            responses["200"]["headers"]["Cache-Control"]["description"],
            "public, max-age=86400, must-revalidate"
        );
        assert!(
            responses["200"]["content"]["application/geo+json"].is_object(),
            "{path}"
        );
        assert!(responses["304"].is_object(), "{path}");
        assert_eq!(
            document["paths"][path]["get"]["parameters"][0]["name"],
            "If-None-Match"
        );
    }
}

#[tokio::test]
async fn every_success_response_of_the_new_endpoints_carries_an_example() {
    let document = document().await;

    for (path, media) in [
        ("/areas", "application/json"),
        ("/areas/{id}", "application/json"),
        ("/areas/compare", "application/json"),
        ("/map/points", "application/geo+json"),
        ("/map/areas", "application/geo+json"),
    ] {
        let example =
            &document["paths"][path]["get"]["responses"]["200"]["content"][media]["example"];
        assert!(example.is_object(), "{path}");
    }
}
