use axum::{Json, Router, routing::get};
use axum_test::TestServer;
use pandu_presentation::extract::ApiQuery;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Params {
    page: u8,
    name: Option<String>,
}

async fn echo(ApiQuery(params): ApiQuery<Params>) -> Json<Value> {
    Json(json!({ "page": params.page, "name": params.name }))
}

fn server() -> TestServer {
    TestServer::new(Router::new().route("/echo", get(echo)))
}

#[tokio::test]
async fn a_well_formed_query_is_deserialized() {
    let response = server().get("/echo?page=3&name=kopi").await;

    response.assert_status_ok();
    assert_eq!(
        response.json::<Value>(),
        json!({ "page": 3, "name": "kopi" })
    );
}

#[tokio::test]
async fn optional_members_may_be_left_out() {
    let response = server().get("/echo?page=0").await;

    assert_eq!(response.json::<Value>(), json!({ "page": 0, "name": null }));
}

#[tokio::test]
async fn every_malformed_query_is_a_problem_json_422_not_axums_plain_400() {
    for query in [
        "",
        "?page=abc",
        "?page=256",
        "?page=-1",
        "?page=",
        "?page=1&page=2",
        "?name=x",
        "?page=1.5",
        "?page=%FF",
    ] {
        let response = server().get(&format!("/echo{query}")).await;

        response.assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
        response.assert_header("content-type", "application/problem+json");
        let body = response.json::<Value>();
        assert_eq!(body["code"], "VALIDATION_FAILED", "{query}");
        assert_eq!(body["errors"][0]["location"], "query", "{query}");
        assert_eq!(body["errors"][0]["code"], "INVALID_QUERY", "{query}");
    }
}

#[tokio::test]
async fn the_rejection_text_of_axum_never_reaches_the_client() {
    let response = server().get("/echo?page=abc").await;

    let text = response.text();
    assert!(!text.contains("Failed to deserialize"));
    assert!(!text.contains("u8"));
    assert!(text.contains("Isian di alamat tidak terbaca"));
}
