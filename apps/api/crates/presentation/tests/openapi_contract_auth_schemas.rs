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

#[tokio::test]
async fn no_response_schema_can_hold_a_password_or_hash() {
    let document = document().await;

    for name in [
        "CurrentUserResponse",
        "UserResponse",
        "BusinessSummaryResponse",
        "BusinessResponse",
    ] {
        let text = document["components"]["schemas"][name]
            .to_string()
            .to_lowercase();
        assert!(
            !text.contains("password") && !text.contains("hash"),
            "{name}"
        );
    }
}

#[tokio::test]
async fn the_error_codes_include_the_auth_codes() {
    let document = document().await;

    let codes = document["components"]["schemas"]["ErrorCode"]["enum"]
        .as_array()
        .unwrap();

    for code in ["UNAUTHORIZED", "FORBIDDEN", "CONFLICT", "TOO_MANY_REQUESTS"] {
        assert!(codes.iter().any(|known| known == code), "{code}");
    }
}

#[tokio::test]
async fn the_request_schemas_list_every_field_as_required_and_the_area_as_nullable() {
    let document = document().await;
    let schemas = &document["components"]["schemas"];

    assert_eq!(
        schemas["RegisterRequest"]["required"],
        serde_json::json!(["name", "email", "password", "businessName"])
    );
    assert_eq!(
        schemas["LoginRequest"]["required"],
        serde_json::json!(["email", "password"])
    );
    assert_eq!(
        schemas["UpdateBusinessRequest"]["required"],
        serde_json::json!([
            "name",
            "stage",
            "areaId",
            "fnbType",
            "customers",
            "priceRange"
        ])
    );
    assert_eq!(
        schemas["UpdateBusinessRequest"]["properties"]["areaId"]["type"],
        serde_json::json!(["integer", "null"])
    );
    assert_eq!(
        schemas["RegisterRequest"]["properties"]["password"]["minLength"],
        12
    );
    assert_eq!(
        schemas["RegisterRequest"]["properties"]["password"]["maxLength"],
        128
    );
}

#[tokio::test]
async fn bodies_and_successes_carry_examples() {
    let document = document().await;

    for (method, path) in [
        ("post", "/auth/register"),
        ("post", "/auth/login"),
        ("put", "/business"),
    ] {
        let content =
            &operation(&document, method, path)["requestBody"]["content"]["application/json"];
        assert!(content["example"].is_object(), "{path}");
        assert_eq!(
            operation(&document, method, path)["requestBody"]["required"],
            true
        );
    }
    for (method, path, status) in [
        ("post", "/auth/register", "201"),
        ("post", "/auth/login", "200"),
        ("get", "/auth/me", "200"),
        ("get", "/business", "200"),
        ("put", "/business", "200"),
    ] {
        let content =
            &operation(&document, method, path)["responses"][status]["content"]["application/json"];
        assert!(content["example"]["data"].is_object(), "{path}");
    }
}
