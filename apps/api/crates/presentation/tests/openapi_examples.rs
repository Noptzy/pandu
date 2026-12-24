use axum::http::StatusCode;
use pandu_testkit::auth_server::{ORIGIN, auth_fixture, owner_cookie};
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
async fn the_register_example_is_well_formed_and_only_its_email_is_already_taken() {
    let fixture = auth_fixture();
    let document = document().await;
    let body = request_example(&document, "post", "/auth/register");

    let taken = fixture
        .server
        .post("/api/auth/register")
        .add_header("origin", ORIGIN)
        .json(&body)
        .await;
    let mut fresh_body = body.clone();
    fresh_body["email"] = Value::from("baru@warung.id");
    let fresh = fixture
        .server
        .post("/api/auth/register")
        .add_header("origin", ORIGIN)
        .json(&fresh_body)
        .await;

    assert_eq!(keys(&body), ["businessName", "email", "name", "password"]);
    taken.assert_status(StatusCode::CONFLICT);
    fresh.assert_status(StatusCode::CREATED);
    let example = response_example(&document, "post", "/auth/register", "201");
    assert_eq!(keys(&example["data"]), keys(&fresh.json::<Value>()["data"]));
}

#[tokio::test]
async fn the_login_example_is_accepted_by_the_real_endpoint() {
    let fixture = auth_fixture();
    let document = document().await;
    let body = request_example(&document, "post", "/auth/login");

    let response = fixture
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&body)
        .await;

    response.assert_status_ok();
    let example = response_example(&document, "post", "/auth/login", "200");
    assert_eq!(
        keys(&example["data"]),
        keys(&response.json::<Value>()["data"])
    );
}

#[tokio::test]
async fn the_current_user_and_business_examples_match_the_live_response_shapes() {
    let fixture = auth_fixture();
    let document = document().await;

    let me = fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", owner_cookie())
        .await
        .json::<Value>();
    let business = fixture
        .server
        .get("/api/business")
        .add_header("cookie", owner_cookie())
        .await
        .json::<Value>();

    let me_example = response_example(&document, "get", "/auth/me", "200");
    let business_example = response_example(&document, "get", "/business", "200");
    assert_eq!(keys(&me_example["data"]), keys(&me["data"]));
    assert_eq!(keys(&me_example["data"]["user"]), keys(&me["data"]["user"]));
    assert_eq!(keys(&business_example["data"]), keys(&business["data"]));
}

#[tokio::test]
async fn the_update_business_example_is_accepted_by_the_real_endpoint() {
    let fixture = auth_fixture();
    let document = document().await;
    let body = request_example(&document, "put", "/business");

    let response = fixture
        .server
        .put("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .json(&body)
        .await;

    response.assert_status_ok();
    let example = response_example(&document, "put", "/business", "200");
    assert_eq!(
        keys(&example["data"]),
        keys(&response.json::<Value>()["data"])
    );
}

#[tokio::test]
async fn the_forgot_password_example_is_accepted_and_its_answer_matches_the_documented_one() {
    let fixture = auth_fixture();
    let document = document().await;
    let body = request_example(&document, "post", "/auth/forgot-password");

    let response = fixture
        .server
        .post("/api/auth/forgot-password")
        .add_header("origin", ORIGIN)
        .json(&body)
        .await;

    response.assert_status(StatusCode::ACCEPTED);
    assert_eq!(
        response.json::<Value>(),
        response_example(&document, "post", "/auth/forgot-password", "202")
    );
}

#[tokio::test]
async fn the_reset_password_example_is_well_formed_and_refused_only_because_its_token_is_unknown() {
    let fixture = auth_fixture();
    let document = document().await;
    let body = request_example(&document, "post", "/auth/reset-password");

    let response = fixture
        .server
        .post("/api/auth/reset-password")
        .add_header("origin", ORIGIN)
        .json(&body)
        .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json::<Value>()["errors"][0]["code"],
        "RESET_TOKEN_INVALID"
    );
}

#[tokio::test]
async fn the_delete_business_example_names_the_owners_own_business() {
    let fixture = auth_fixture();
    let document = document().await;
    let body = request_example(&document, "delete", "/business");

    let response = fixture
        .server
        .delete("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .json(&body)
        .await;

    response.assert_status(StatusCode::NO_CONTENT);
}
