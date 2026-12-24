use axum::{Router, routing::get};
use axum_test::TestServer;
use pandu_presentation::extract::{ApiPath, ApiQuery};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Params {
    page: u8,
}

async fn query(ApiQuery(params): ApiQuery<Params>) -> String {
    params.page.to_string()
}

async fn path(ApiPath(_): ApiPath<u8>) {}

fn server() -> TestServer {
    TestServer::new(
        Router::new()
            .route("/q", get(query))
            .route("/p/{value}", get(path)),
    )
}

#[tokio::test]
async fn a_query_rejection_names_the_query_with_a_friendly_indonesian_text() {
    let body = server().get("/q?page=x").await.json::<Value>();

    assert_eq!(body["status"], 422);
    assert_eq!(
        body["errors"][0]["detail"],
        "Isian di alamat tidak terbaca. Periksa kembali lalu coba lagi."
    );
}

#[tokio::test]
async fn a_path_rejection_names_the_path_with_a_friendly_indonesian_text() {
    let body = server().get("/p/x").await.json::<Value>();

    assert_eq!(body["status"], 422);
    assert_eq!(
        body["errors"][0]["detail"],
        "Nomor atau nama di alamat tidak benar. Periksa kembali alamat yang dipakai."
    );
}

#[tokio::test]
async fn both_rejections_have_stable_machine_codes() {
    let server = server();

    let query = server.get("/q").await.json::<Value>();
    let path = server.get("/p/999").await.json::<Value>();

    assert_eq!(query["errors"][0]["code"], "INVALID_QUERY");
    assert_eq!(path["errors"][0]["code"], "INVALID_PATH");
    assert_eq!(query["code"], "VALIDATION_FAILED");
    assert_eq!(path["code"], "VALIDATION_FAILED");
}
