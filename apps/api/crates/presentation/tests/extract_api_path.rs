use axum::{Json, Router, routing::get};
use axum_test::TestServer;
use pandu_presentation::extract::ApiPath;
use serde_json::{Value, json};

async fn by_number(ApiPath(number): ApiPath<u8>) -> Json<Value> {
    Json(json!({ "number": number }))
}

async fn without_params(ApiPath(number): ApiPath<u8>) -> Json<Value> {
    Json(json!({ "number": number }))
}

fn server() -> TestServer {
    TestServer::new(
        Router::new()
            .route("/n/{number}", get(by_number))
            .route("/none", get(without_params)),
    )
}

#[tokio::test]
async fn a_well_formed_segment_is_deserialized() {
    let response = server().get("/n/200").await;

    response.assert_status_ok();
    assert_eq!(response.json::<Value>(), json!({ "number": 200 }));
}

#[tokio::test]
async fn every_malformed_segment_is_a_problem_json_422() {
    for segment in [
        "abc",
        "256",
        "-1",
        "1.5",
        "%FF",
        "%20",
        "9999999999999999999999",
    ] {
        let response = server().get(&format!("/n/{segment}")).await;

        response.assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
        response.assert_header("content-type", "application/problem+json");
        let body = response.json::<Value>();
        assert_eq!(body["errors"][0]["location"], "path", "{segment}");
        assert_eq!(body["errors"][0]["code"], "INVALID_PATH", "{segment}");
    }
}

#[tokio::test]
async fn the_rejection_text_of_axum_never_reaches_the_client() {
    let text = server().get("/n/abc").await.text();

    assert!(!text.contains("Cannot parse"));
    assert!(!text.contains("u8"));
    assert!(text.contains("Nomor atau nama di alamat tidak benar"));
}

#[tokio::test]
async fn a_route_without_path_parameters_is_a_500_that_says_nothing_internal() {
    let response = server().get("/none").await;

    response.assert_status(axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    response.assert_header("content-type", "application/problem+json");
    let body = response.json::<Value>();
    assert_eq!(body["code"], "INTERNAL_ERROR");
    assert!(!response.text().contains("path"));
}
