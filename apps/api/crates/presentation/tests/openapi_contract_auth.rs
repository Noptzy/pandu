use pandu_testkit::auth_server::auth_fixture;
use serde_json::Value;

async fn document() -> Value {
    auth_fixture()
        .server
        .get("/api/openapi.json")
        .await
        .json::<Value>()
}

fn operation<'a>(document: &'a Value, method: &str, path: &str) -> &'a Value {
    &document["paths"][path][method]
}

const OPERATIONS: [(&str, &str, &[&str]); 8] = [
    (
        "post",
        "/auth/forgot-password",
        &["202", "403", "415", "422", "429", "500", "503"],
    ),
    (
        "post",
        "/auth/reset-password",
        &["204", "403", "415", "422", "429", "500", "503"],
    ),
    (
        "delete",
        "/business",
        &["204", "401", "403", "404", "415", "422", "500", "503"],
    ),
    (
        "post",
        "/auth/register",
        &["201", "403", "409", "415", "422", "429", "500", "503"],
    ),
    (
        "post",
        "/auth/login",
        &["200", "401", "403", "415", "422", "429", "500", "503"],
    ),
    ("post", "/auth/logout", &["204", "403", "415", "500", "503"]),
    ("get", "/auth/me", &["200", "401", "403", "500", "503"]),
    (
        "put",
        "/business",
        &["200", "401", "403", "404", "415", "422", "500", "503"],
    ),
];

#[tokio::test]
async fn the_session_cookie_is_declared_as_a_security_scheme() {
    let document = document().await;

    let scheme = &document["components"]["securitySchemes"]["cookieAuth"];

    assert_eq!(scheme["type"], "apiKey");
    assert_eq!(scheme["in"], "cookie");
    assert_eq!(scheme["name"], "pandu_session");
}

#[tokio::test]
async fn only_the_owner_routes_require_the_cookie() {
    let document = document().await;

    for (method, path) in [
        ("get", "/auth/me"),
        ("get", "/business"),
        ("put", "/business"),
        ("delete", "/business"),
    ] {
        let security = &operation(&document, method, path)["security"];
        assert_eq!(security[0]["cookieAuth"], serde_json::json!([]), "{path}");
    }
    for (method, path) in [
        ("post", "/auth/register"),
        ("post", "/auth/login"),
        ("post", "/auth/logout"),
        ("post", "/auth/forgot-password"),
        ("post", "/auth/reset-password"),
        ("get", "/areas"),
        ("get", "/map/points"),
    ] {
        assert!(
            operation(&document, method, path)["security"].is_null(),
            "{path}"
        );
    }
}

#[tokio::test]
async fn every_operation_documents_its_statuses_and_errors_as_problem_json() {
    let document = document().await;

    for (method, path, statuses) in OPERATIONS {
        let responses = &operation(&document, method, path)["responses"];
        for status in statuses {
            assert!(responses[status].is_object(), "{method} {path} {status}");
            if status.starts_with(['4', '5']) {
                assert_eq!(
                    responses[status]["content"]["application/problem+json"]["schema"]["$ref"],
                    "#/components/schemas/ProblemDetails",
                    "{path} {status}"
                );
            }
        }
        assert_eq!(
            responses.as_object().unwrap().len(),
            statuses.len(),
            "{path}"
        );
    }
}

#[tokio::test]
async fn sign_in_responses_document_the_cookie_and_throttling_documents_retry_after() {
    let document = document().await;

    for (path, status) in [
        ("/auth/register", "201"),
        ("/auth/login", "200"),
        ("/auth/logout", "204"),
    ] {
        let headers = &operation(&document, "post", path)["responses"][status]["headers"];
        assert!(headers["Set-Cookie"].is_object(), "{path}");
    }
    for path in [
        "/auth/register",
        "/auth/login",
        "/auth/forgot-password",
        "/auth/reset-password",
    ] {
        let headers = &operation(&document, "post", path)["responses"]["429"]["headers"];
        assert_eq!(
            headers["Retry-After"]["schema"]["type"], "integer",
            "{path}"
        );
    }
}
