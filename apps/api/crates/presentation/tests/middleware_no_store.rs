use axum::{
    Router, http::header::CACHE_CONTROL, middleware::map_response, response::IntoResponse,
    routing::get,
};
use axum_test::TestServer;
use pandu_presentation::middleware::no_store;

#[tokio::test]
async fn marks_every_response_as_not_cacheable() {
    let server = TestServer::new(
        Router::new()
            .route("/", get(|| async { "isi" }))
            .layer(map_response(no_store)),
    );

    let response = server.get("/").await;

    response.assert_header("cache-control", "no-store");
    assert_eq!(response.text(), "isi");
}

#[tokio::test]
async fn replaces_a_cache_policy_set_earlier_and_covers_errors_too() {
    let server = TestServer::new(
        Router::new()
            .route(
                "/",
                get(|| async {
                    ([(CACHE_CONTROL, "public, max-age=86400")], "isi").into_response()
                }),
            )
            .layer(map_response(no_store)),
    );

    server
        .get("/")
        .await
        .assert_header("cache-control", "no-store");
    server
        .get("/tidak-ada")
        .await
        .assert_header("cache-control", "no-store");
}
