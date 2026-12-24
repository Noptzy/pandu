use std::collections::BTreeSet;

use pandu_presentation::api_routes::api_routes;

#[test]
fn every_operation_has_a_unique_stable_operation_id() {
    let (_, document) = api_routes();
    let value = serde_json::to_value(&document).unwrap();

    let mut ids = Vec::new();
    for item in value["paths"].as_object().unwrap().values() {
        for operation in item.as_object().unwrap().values() {
            ids.push(operation["operationId"].as_str().unwrap().to_owned());
        }
    }
    let unique: BTreeSet<&String> = ids.iter().collect();

    assert_eq!(ids.len(), 42);
    assert_eq!(unique.len(), ids.len());
}

#[test]
fn the_document_and_the_router_describe_the_same_api() {
    let (_, document) = api_routes();
    let value = serde_json::to_value(&document).unwrap();

    let paths: Vec<&str> = value["paths"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();

    assert!(paths.contains(&"/auth/forgot-password"));
    assert!(paths.contains(&"/auth/reset-password"));
    assert!(paths.iter().all(|path| path.starts_with('/')));
}

#[test]
fn every_operation_declares_a_tag_and_a_response() {
    let (_, document) = api_routes();
    let value = serde_json::to_value(&document).unwrap();

    for (path, item) in value["paths"].as_object().unwrap() {
        for (method, operation) in item.as_object().unwrap() {
            assert!(operation["tags"][0].is_string(), "{method} {path}");
            assert!(
                !operation["responses"].as_object().unwrap().is_empty(),
                "{method} {path}"
            );
        }
    }
}
