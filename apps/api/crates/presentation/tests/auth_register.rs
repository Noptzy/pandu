use axum::http::StatusCode;
use pandu_testkit::auth_server::{ORIGIN, PASSWORD, auth_fixture, token_in};
use serde_json::{Value, json};

fn body(email: &str) -> Value {
    json!({
        "name": "Budi Santoso",
        "email": email,
        "password": PASSWORD,
        "businessName": "Warung Budi Baru"
    })
}

#[tokio::test]
async fn creates_the_account_signs_in_and_sets_a_hardened_cookie() {
    let fixture = auth_fixture();

    let response = fixture
        .server
        .post("/api/auth/register")
        .add_header("origin", ORIGIN)
        .json(&body("baru@warung.id"))
        .await;

    response.assert_status(StatusCode::CREATED);
    let json = response.json::<Value>();
    assert_eq!(json["data"]["user"]["name"], "Budi Santoso");
    assert_eq!(json["data"]["user"]["firstName"], "Budi");
    assert_eq!(json["data"]["user"]["email"], "baru@warung.id");
    assert_eq!(json["data"]["business"]["name"], "Warung Budi Baru");
    assert_eq!(json["data"]["onboarded"], false);
    assert_eq!(json.as_object().unwrap().len(), 1);
    let cookie = response.header("set-cookie").to_str().unwrap().to_owned();
    assert!(cookie.starts_with("pandu_session="));
    for attribute in [
        "HttpOnly",
        "SameSite=Lax",
        "Path=/",
        "Secure",
        "Max-Age=43200",
    ] {
        assert!(cookie.contains(attribute), "{attribute}");
    }
    assert!(fixture.ports.sessions.get(&token_in(&cookie)).is_some());
    response.assert_header("cache-control", "no-store");
}

#[tokio::test]
async fn the_response_never_carries_a_password_or_a_hash() {
    let response = auth_fixture()
        .server
        .post("/api/auth/register")
        .add_header("origin", ORIGIN)
        .json(&body("baru@warung.id"))
        .await;

    let text = response.text();

    assert!(!text.contains(PASSWORD));
    assert!(!text.contains("fake-hash"));
    assert!(!text.to_lowercase().contains("hash"));
}

#[tokio::test]
async fn a_taken_email_in_any_case_is_a_409_with_the_field() {
    for email in [
        "rani@kopisenja.id",
        "RANI@KopiSenja.ID",
        " rani@kopisenja.id ",
    ] {
        let fixture = auth_fixture();

        let response = fixture
            .server
            .post("/api/auth/register")
            .add_header("origin", ORIGIN)
            .json(&body(email))
            .await;

        response.assert_status(StatusCode::CONFLICT);
        response.assert_header("content-type", "application/problem+json");
        let json = response.json::<Value>();
        assert_eq!(json["code"], "CONFLICT");
        assert_eq!(json["errors"][0]["location"], "body.email");
        assert_eq!(json["errors"][0]["code"], "EMAIL_TAKEN");
        assert!(response.maybe_header("set-cookie").is_none());
    }
}

#[tokio::test]
async fn every_wrong_field_is_listed_with_a_location_and_a_code() {
    let response = auth_fixture()
        .server
        .post("/api/auth/register")
        .add_header("origin", ORIGIN)
        .json(&json!({"name": "A", "email": "x", "password": "pendek", "businessName": "K"}))
        .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    let json = response.json::<Value>();
    assert_eq!(json["code"], "VALIDATION_FAILED");
    let found: Vec<(&str, &str)> = json["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| {
            (
                issue["location"].as_str().unwrap(),
                issue["code"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("body.name", "NAME_TOO_SHORT"),
            ("body.email", "EMAIL_INVALID"),
            ("body.password", "PASSWORD_TOO_SHORT"),
            ("body.businessName", "BUSINESS_NAME_TOO_SHORT"),
        ]
    );
}

#[tokio::test]
async fn an_empty_object_reports_every_field_as_required() {
    let response = auth_fixture()
        .server
        .post("/api/auth/register")
        .add_header("origin", ORIGIN)
        .json(&json!({}))
        .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    let codes: Vec<String> = response.json::<Value>()["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| issue["code"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        codes,
        [
            "NAME_REQUIRED",
            "EMAIL_REQUIRED",
            "PASSWORD_REQUIRED",
            "BUSINESS_NAME_REQUIRED"
        ]
    );
}

#[tokio::test]
async fn password_lengths_of_eleven_and_one_hundred_twenty_nine_are_refused() {
    for (password, code) in [
        ("a".repeat(11), "PASSWORD_TOO_SHORT"),
        ("a".repeat(129), "PASSWORD_TOO_LONG"),
    ] {
        let mut payload = body("baru@warung.id");
        payload["password"] = Value::String(password);

        let response = auth_fixture()
            .server
            .post("/api/auth/register")
            .add_header("origin", ORIGIN)
            .json(&payload)
            .await;

        response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(response.json::<Value>()["errors"][0]["code"], code);
    }
}

#[tokio::test]
async fn unicode_names_and_emoji_are_accepted_and_returned_as_typed() {
    let mut payload = body("baru@warung.id");
    payload["name"] = json!("Wulan 🌙 Ñandú");
    payload["businessName"] = json!("Kedai Kopi ☕");

    let response = auth_fixture()
        .server
        .post("/api/auth/register")
        .add_header("origin", ORIGIN)
        .json(&payload)
        .await;

    response.assert_status(StatusCode::CREATED);
    let json = response.json::<Value>();
    assert_eq!(json["data"]["user"]["firstName"], "Wulan");
    assert_eq!(json["data"]["business"]["name"], "Kedai Kopi ☕");
}
