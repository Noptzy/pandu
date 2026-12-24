use axum::http::StatusCode;
use pandu_testkit::auth_server::{ORIGIN, auth_fixture, owner_cookie};
use pandu_testkit::decision_seed::{SEEDED_APPROVAL_ID, SEEDED_WATCHLIST_ID};
use serde_json::Value;

async fn document() -> Value {
    auth_fixture()
        .server
        .get("/api/openapi.json")
        .await
        .json::<Value>()
}

fn request_example(document: &Value, method: &str, path: &str) -> Value {
    document["paths"][path][method]["requestBody"]["content"]["application/json"]["example"].clone()
}

fn response_example(document: &Value, method: &str, path: &str, status: &str) -> Value {
    document["paths"][path][method]["responses"][status]["content"]["application/json"]["example"]
        .clone()
}

fn keys(value: &Value) -> Vec<String> {
    let mut found: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
    found.sort();
    found
}

#[tokio::test]
async fn the_approval_examples_match_the_live_response_shapes() {
    let document = document().await;

    for (decision, expected) in [("approve", "approved"), ("reject", "rejected")] {
        let fixture = auth_fixture();
        let response = fixture
            .server
            .post(&format!("/api/approvals/{SEEDED_APPROVAL_ID}/{decision}"))
            .add_header("origin", ORIGIN)
            .add_header("cookie", owner_cookie())
            .content_type("application/json")
            .await
            .json::<Value>();

        let path = format!("/approvals/{{id}}/{decision}");
        let example = response_example(&document, "post", &path, "200");
        assert_eq!(keys(&example["data"]), keys(&response["data"]));
        assert_eq!(example["data"]["status"], expected);
        assert_eq!(response["data"]["status"], expected);
    }
}

#[tokio::test]
async fn the_approval_list_example_matches_the_live_list() {
    let fixture = auth_fixture();
    let document = document().await;

    let live = fixture
        .server
        .get("/api/approvals")
        .add_header("cookie", owner_cookie())
        .await
        .json::<Value>();

    let example = response_example(&document, "get", "/approvals", "200");
    assert_eq!(keys(&example["data"][0]), keys(&live["data"][0]));
}

#[tokio::test]
async fn the_add_watchlist_example_is_accepted_and_matches_the_live_shape() {
    let fixture = auth_fixture();
    let document = document().await;
    let body = request_example(&document, "post", "/watchlist");

    let response = fixture
        .server
        .post("/api/watchlist")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .json(&body)
        .await;

    response.assert_status(StatusCode::CREATED);
    let example = response_example(&document, "post", "/watchlist", "201");
    assert_eq!(
        keys(&example["data"]),
        keys(&response.json::<Value>()["data"])
    );
}

#[tokio::test]
async fn the_watchlist_list_example_matches_the_live_list_and_the_id_can_be_removed() {
    let fixture = auth_fixture();
    let document = document().await;

    let live = fixture
        .server
        .get("/api/watchlist")
        .add_header("cookie", owner_cookie())
        .await
        .json::<Value>();
    let removal = fixture
        .server
        .delete(&format!("/api/watchlist/{SEEDED_WATCHLIST_ID}"))
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .content_type("application/json")
        .await;

    let example = response_example(&document, "get", "/watchlist", "200");
    assert_eq!(keys(&example["data"][0]), keys(&live["data"][0]));
    removal.assert_status(StatusCode::NO_CONTENT);
}
