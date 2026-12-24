#[path = "common/fixture.rs"]
mod fixture;

use axum::http::StatusCode;
use fixture::fixture;
use serde_json::Value;

async fn problem_of(path: &str) -> (StatusCode, String, Value) {
    let response = fixture(true).0.get(path).await;
    let content_type = response.header("content-type").to_str().unwrap().to_owned();
    (
        response.status_code(),
        content_type,
        response.json::<Value>(),
    )
}

#[tokio::test]
async fn an_unknown_path_under_api_is_a_404_problem_in_indonesian() {
    for path in [
        "/api/nowhere",
        "/api/areas/1/2/3",
        "/api/map",
        "/api/map/points/extra",
        "/api",
    ] {
        let (status, content_type, body) = problem_of(path).await;

        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(content_type, "application/problem+json", "{path}");
        assert_eq!(body["code"], "NOT_FOUND", "{path}");
        assert_eq!(
            body["detail"],
            "Alamat yang diminta tidak ada. Periksa kembali alamat yang dipakai."
        );
    }
}

#[tokio::test]
async fn an_unknown_path_outside_api_is_a_404_problem_too() {
    for path in ["/", "/health", "/nowhere", "/areas"] {
        let (status, content_type, body) = problem_of(path).await;

        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(content_type, "application/problem+json", "{path}");
        assert_eq!(body["status"], 404);
    }
}

#[tokio::test]
async fn paths_are_case_sensitive_and_trailing_slashes_do_not_match() {
    for path in [
        "/api/Areas?profile=coffee",
        "/api/areas/?profile=coffee",
        "/api/MAP/points",
    ] {
        let (status, ..) = problem_of(path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn a_wrong_method_is_a_405_problem_that_names_no_internals() {
    let server = fixture(true).0;

    for path in [
        "/api/health",
        "/api/areas",
        "/api/areas/1",
        "/api/areas/compare",
        "/api/map/points",
        "/api/map/areas",
    ] {
        let response = server.post(path).await;

        response.assert_status(StatusCode::METHOD_NOT_ALLOWED);
        response.assert_header("content-type", "application/problem+json");
        let body = response.json::<Value>();
        assert_eq!(body["code"], "BAD_REQUEST", "{path}");
        assert_eq!(
            body["detail"], "Cara akses ini tidak didukung untuk alamat tersebut.",
            "{path}"
        );
    }
}

#[tokio::test]
async fn the_docs_routes_get_the_same_treatment_when_exposed() {
    let server = fixture(true).0;

    server
        .post("/api/openapi.json")
        .await
        .assert_status(StatusCode::METHOD_NOT_ALLOWED);
    server
        .get("/api/docs/nowhere")
        .await
        .assert_status(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unsafe_looking_paths_are_plain_404s_not_errors() {
    let server = fixture(true).0;

    for path in [
        "/api/../etc/passwd",
        "/api/%00",
        "/api/areas/%2e%2e",
        "/api//areas",
    ] {
        let status = server.get(path).await.status_code();
        assert!(status.is_client_error(), "{path} gave {status}");
    }
}

#[tokio::test]
async fn a_timeout_is_a_503_problem_whatever_the_error_was() {
    use axum::response::IntoResponse;
    use pandu_presentation::problem::fallbacks::timed_out;

    let response = timed_out("alasan internal".into()).await.into_response();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.headers()["retry-after"], "5");
}

#[tokio::test]
async fn a_panic_of_any_payload_type_is_a_generic_500_problem() {
    use axum::body::to_bytes;
    use pandu_presentation::problem::fallbacks::panicked;

    let payloads: [Box<dyn std::any::Any + Send>; 3] = [
        Box::new("teks statis rahasia"),
        Box::new("teks dinamis rahasia".to_owned()),
        Box::new(42_u8),
    ];
    for payload in payloads {
        let response = panicked(payload.as_ref());

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            response.headers()["content-type"],
            "application/problem+json"
        );
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert!(!String::from_utf8_lossy(&body).contains("rahasia"));
    }
}
