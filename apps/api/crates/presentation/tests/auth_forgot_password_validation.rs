use axum::http::StatusCode;
use pandu_testkit::auth_server::{ORIGIN, auth_fixture};
use serde_json::{Value, json};

async fn post(body: &Value) -> axum_test::TestResponse {
    auth_fixture()
        .server
        .post("/api/auth/forgot-password")
        .add_header("origin", ORIGIN)
        .json(body)
        .await
}

async fn code_of(body: &Value) -> (StatusCode, String) {
    let response = post(body).await;
    let json = response.json::<Value>();
    let code = json["errors"][0]["code"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    (response.status_code(), code)
}

#[tokio::test]
async fn a_missing_or_blank_email_is_422_email_required() {
    for body in [json!({}), json!({"email": ""}), json!({"email": "   "})] {
        assert_eq!(
            code_of(&body).await,
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                "EMAIL_REQUIRED".to_owned()
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn a_malformed_email_is_422_email_invalid() {
    for email in [
        "bukan-email",
        "a@b",
        "a@@b.id",
        "dua spasi@x.id",
        "@x.id",
        "x@",
    ] {
        assert_eq!(
            code_of(&json!({ "email": email })).await,
            (StatusCode::UNPROCESSABLE_ENTITY, "EMAIL_INVALID".to_owned()),
            "{email}"
        );
    }
}

#[tokio::test]
async fn an_email_over_254_characters_is_422_email_too_long() {
    let long = format!("{}@warung.id", "a".repeat(250));

    assert_eq!(
        code_of(&json!({ "email": long })).await,
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            "EMAIL_TOO_LONG".to_owned()
        )
    );
}

#[tokio::test]
async fn a_long_but_valid_email_is_accepted_like_any_other() {
    let local = "a".repeat(60);
    let domain = format!("{}.{}.id", "b".repeat(60), "c".repeat(60));
    let email = format!("{local}@{domain}");

    let response = post(&json!({ "email": email })).await;

    assert!(email.len() <= 254);
    response.assert_status(StatusCode::ACCEPTED);
}

#[tokio::test]
async fn the_error_is_a_problem_json_with_the_field_location_and_no_account_hint() {
    let response = post(&json!({"email": "bukan-email"})).await;

    response.assert_header("content-type", "application/problem+json");
    let json = response.json::<Value>();
    assert_eq!(json["code"], "VALIDATION_FAILED");
    assert_eq!(json["errors"][0]["location"], "body.email");
    assert!(json["requestId"].is_string());
}

#[tokio::test]
async fn wrong_types_and_broken_json_are_client_errors_never_a_500() {
    let fixture = auth_fixture();
    for body in [
        json!({"email": 5}),
        json!({"email": ["a@b.id"]}),
        json!("teks"),
        json!(null),
    ] {
        let response = fixture
            .server
            .post("/api/auth/forgot-password")
            .add_header("origin", ORIGIN)
            .json(&body)
            .await;

        assert_eq!(
            response.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{body}"
        );
    }
    let broken = fixture
        .server
        .post("/api/auth/forgot-password")
        .add_header("origin", ORIGIN)
        .content_type("application/json")
        .bytes("{ rusak".into())
        .await;
    broken.assert_status(StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn unknown_extra_fields_are_ignored() {
    let response = post(&json!({"email": "a@warung.id", "role": "admin"})).await;

    response.assert_status(StatusCode::ACCEPTED);
}

#[tokio::test]
async fn a_cross_site_origin_a_missing_origin_and_a_wrong_content_type_are_refused() {
    let fixture = auth_fixture();

    let foreign = fixture
        .server
        .post("/api/auth/forgot-password")
        .add_header("origin", "https://jahat.example")
        .json(&json!({"email": "a@warung.id"}))
        .await;
    let missing = fixture
        .server
        .post("/api/auth/forgot-password")
        .json(&json!({"email": "a@warung.id"}))
        .await;
    let text = fixture
        .server
        .post("/api/auth/forgot-password")
        .add_header("origin", ORIGIN)
        .content_type("text/plain")
        .text("email=a@warung.id")
        .await;

    foreign.assert_status(StatusCode::FORBIDDEN);
    missing.assert_status(StatusCode::FORBIDDEN);
    text.assert_status(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(fixture.recovery.mailer.attempts(), 0);
}

#[tokio::test]
async fn a_get_is_not_allowed() {
    auth_fixture()
        .server
        .get("/api/auth/forgot-password")
        .await
        .assert_status(StatusCode::METHOD_NOT_ALLOWED);
}
