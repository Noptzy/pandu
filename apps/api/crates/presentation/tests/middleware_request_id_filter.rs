use axum::{Router, http::HeaderValue, middleware::from_fn, routing::get};
use axum_test::TestServer;
use pandu_presentation::middleware::{
    REQUEST_ID_MAX_LENGTH, discard_unusable_request_id, is_usable_request_id,
};

fn server() -> TestServer {
    let router = Router::new()
        .route(
            "/seen",
            get(|headers: axum::http::HeaderMap| async move {
                headers
                    .get("x-request-id")
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or("kosong")
                    .to_owned()
            }),
        )
        .layer(from_fn(discard_unusable_request_id));
    TestServer::new(router)
}

#[test]
fn ordinary_identifiers_are_usable() {
    for id in [
        "abc-123",
        "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
        "01JD8Z3Q.trace:42_a",
        "x",
    ] {
        assert!(is_usable_request_id(id.as_bytes()), "{id}");
    }
}

#[test]
fn empty_overlong_and_odd_characters_are_not_usable() {
    let at_limit = "a".repeat(REQUEST_ID_MAX_LENGTH);
    let past_limit = "a".repeat(REQUEST_ID_MAX_LENGTH + 1);
    assert!(is_usable_request_id(at_limit.as_bytes()));
    for id in [
        "",
        past_limit.as_str(),
        "ada spasi",
        "tab\there",
        "garis/miring",
        "kutip\"",
        "<script>",
        "emoji-\u{1f680}",
        "ñandú",
        "baris\nbaru",
    ] {
        assert!(!is_usable_request_id(id.as_bytes()), "{id:?}");
    }
}

#[tokio::test]
async fn a_usable_identifier_passes_through_untouched() {
    let response = server()
        .get("/seen")
        .add_header("x-request-id", HeaderValue::from_static("abc-123"))
        .await;

    response.assert_text("abc-123");
}

#[tokio::test]
async fn an_unusable_identifier_is_removed_before_the_handler_sees_it() {
    for id in ["ada spasi", &"z".repeat(10_000), "<b>x</b>"] {
        let response = server()
            .get("/seen")
            .add_header("x-request-id", HeaderValue::from_str(id).unwrap())
            .await;

        response.assert_text("kosong");
    }
}

#[tokio::test]
async fn a_request_without_an_identifier_is_left_alone() {
    server().get("/seen").await.assert_text("kosong");
}

#[tokio::test]
async fn one_bad_value_among_several_removes_them_all() {
    let response = server()
        .get("/seen")
        .add_header("x-request-id", HeaderValue::from_static("bagus"))
        .add_header("x-request-id", HeaderValue::from_static("jelek jelek"))
        .await;

    response.assert_text("kosong");
}
