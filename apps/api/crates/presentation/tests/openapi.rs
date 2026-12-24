#[path = "common/fixture.rs"]
mod fixture;
#[path = "common/operations_kitchen.rs"]
mod operations_kitchen;

use axum::http::StatusCode;
use fixture::fixture;
use operations_kitchen::KITCHEN_OPERATIONS;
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

#[tokio::test]
async fn openapi_document_is_served_as_json() {
    let response = fixture(true).0.get("/api/openapi.json").await;

    response.assert_status_ok();
    response.assert_header("content-type", "application/json");
}

#[tokio::test]
async fn openapi_document_declares_a_3_1_version() {
    let document = document().await;

    assert!(document["openapi"].as_str().unwrap().starts_with("3.1"));
}

#[tokio::test]
async fn openapi_document_lists_every_operation_with_a_stable_id_and_tag() {
    let document = document().await;

    let mut table: Vec<(String, String, String, String)> = operations(&document)
        .into_iter()
        .map(|(method, path, operation)| {
            (
                method,
                path,
                operation["operationId"].as_str().unwrap().to_owned(),
                operation["tags"][0].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    table.sort();

    let expected = [
        ("get", "/areas", "listAreas", "areas"),
        ("get", "/areas/compare", "compareAreas", "areas"),
        ("get", "/areas/{id}", "getArea", "areas"),
        ("get", "/auth/me", "getCurrentUser", "auth"),
        ("get", "/business", "getBusiness", "business"),
        ("get", "/health", "getHealth", "health"),
        ("get", "/readyz", "getReadiness", "health"),
        ("get", "/map/areas", "getMapAreas", "map"),
        ("get", "/map/points", "getMapPoints", "map"),
        ("delete", "/business", "deleteBusiness", "business"),
        (
            "post",
            "/auth/forgot-password",
            "requestPasswordReset",
            "auth",
        ),
        ("post", "/auth/reset-password", "resetPassword", "auth"),
        ("post", "/auth/activity", "recordActivity", "auth"),
        ("post", "/auth/login", "loginAccount", "auth"),
        ("post", "/auth/logout", "logoutAccount", "auth"),
        ("post", "/auth/register", "registerAccount", "auth"),
        ("put", "/business", "updateBusiness", "business"),
        ("get", "/approvals", "listApprovals", "approvals"),
        (
            "get",
            "/assistant/conversations",
            "listConversations",
            "assistant",
        ),
        (
            "get",
            "/assistant/conversations/{id}",
            "readConversation",
            "assistant",
        ),
        (
            "post",
            "/assistant/messages",
            "sendAssistantMessage",
            "assistant",
        ),
        (
            "post",
            "/approvals/{id}/approve",
            "approveApproval",
            "approvals",
        ),
        (
            "post",
            "/approvals/{id}/reject",
            "rejectApproval",
            "approvals",
        ),
        ("get", "/watchlist", "listWatchlist", "watchlist"),
        ("post", "/watchlist", "addWatchlistItem", "watchlist"),
        (
            "delete",
            "/watchlist/{id}",
            "removeWatchlistItem",
            "watchlist",
        ),
    ];
    let mut expected: Vec<(String, String, String, String)> = expected
        .iter()
        .chain(KITCHEN_OPERATIONS.iter())
        .map(|(method, path, id, tag)| {
            (
                (*method).to_owned(),
                (*path).to_owned(),
                (*id).to_owned(),
                (*tag).to_owned(),
            )
        })
        .collect();
    expected.sort();
    assert_eq!(table, expected);
}

#[tokio::test]
async fn openapi_document_mounts_operations_under_the_api_server() {
    let document = document().await;

    assert_eq!(document["servers"][0]["url"], "/api");
}

#[tokio::test]
async fn openapi_document_has_title_and_cargo_version() {
    let document = document().await;

    assert_eq!(document["info"]["title"], "PANDU API");
    assert_eq!(document["info"]["version"], env!("CARGO_PKG_VERSION"));
}

#[tokio::test]
async fn openapi_document_describes_the_health_response_schema() {
    let document = document().await;

    let schema = &document["components"]["schemas"]["HealthResponse"];
    assert_eq!(
        schema["properties"]["status"]["$ref"],
        "#/components/schemas/HealthStatus"
    );
    assert_eq!(
        document["components"]["schemas"]["HealthStatus"]["enum"][0],
        "ok"
    );
}

#[tokio::test]
async fn openapi_document_lists_no_undeclared_paths() {
    let document = document().await;

    assert_eq!(document["paths"].as_object().unwrap().len(), 34);
}

#[tokio::test]
async fn openapi_document_is_hidden_when_docs_are_not_exposed() {
    let server = fixture(false).0;

    server
        .get("/api/openapi.json")
        .await
        .assert_status(StatusCode::NOT_FOUND);
}
