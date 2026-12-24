use axum::{Router, routing::post};
use axum_test::TestServer;
use pandu_presentation::extract::ApiJson;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Payload {
    count: u8,
}

async fn echo(ApiJson(payload): ApiJson<Payload>) -> String {
    payload.count.to_string()
}

fn server() -> TestServer {
    TestServer::new(Router::new().route("/", post(echo)))
}

#[tokio::test]
async fn reads_a_well_formed_body() {
    let response = server().post("/").json(&json!({"count": 7})).await;

    assert_eq!(response.text(), "7");
}

#[tokio::test]
async fn unreadable_json_is_a_400_problem() {
    for body in ["{", "", "{\"count\":", "bukan json", "\u{feff}{}"] {
        let response = server()
            .post("/")
            .content_type("application/json")
            .bytes(body.as_bytes().to_vec().into())
            .await;

        response.assert_status_bad_request();
        response.assert_header("content-type", "application/problem+json");
        assert_eq!(response.json::<Value>()["code"], "BAD_REQUEST", "{body:?}");
    }
}

#[tokio::test]
async fn json_of_the_wrong_shape_is_a_422_problem_naming_the_body() {
    for body in [
        json!({}),
        json!({"count": "7"}),
        json!({"count": 300}),
        json!("1"),
        json!(null),
    ] {
        let response = server().post("/").json(&body).await;

        response.assert_status_unprocessable_entity();
        let json = response.json::<Value>();
        assert_eq!(json["code"], "VALIDATION_FAILED", "{body}");
        assert_eq!(json["errors"][0]["location"], "body");
        assert_eq!(json["errors"][0]["code"], "INVALID_BODY");
    }
}

#[tokio::test]
async fn a_body_that_is_not_json_by_header_is_a_415_problem() {
    for media in [
        "text/plain",
        "application/x-www-form-urlencoded",
        "multipart/form-data",
    ] {
        let response = server().post("/").content_type(media).text("count=1").await;

        response.assert_status(axum::http::StatusCode::UNSUPPORTED_MEDIA_TYPE);
        response.assert_header("content-type", "application/problem+json");
    }
}
