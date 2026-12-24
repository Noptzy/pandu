use pandu_testkit::auth_server::auth_fixture;
use serde_json::Value;

async fn document() -> Value {
    auth_fixture()
        .server
        .get("/api/openapi.json")
        .await
        .json::<Value>()
}

fn schema<'a>(document: &'a Value, name: &str) -> &'a Value {
    &document["components"]["schemas"][name]
}

#[tokio::test]
async fn forgot_password_documents_a_202_with_an_identical_body_for_every_email() {
    let document = document().await;

    let operation = &document["paths"]["/auth/forgot-password"]["post"];

    assert_eq!(operation["operationId"], "requestPasswordReset");
    assert!(operation["security"].is_null());
    assert!(
        operation["description"]
            .as_str()
            .unwrap()
            .contains("selalu sama")
    );
    assert!(
        operation["description"]
            .as_str()
            .unwrap()
            .contains("30 menit")
    );
    assert_eq!(
        operation["responses"]["202"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/AcceptedEnvelope"
    );
    assert_eq!(
        operation["responses"]["202"]["content"]["application/json"]["example"],
        serde_json::json!({"data": {"accepted": true}})
    );
    assert_eq!(
        operation["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/ForgotPasswordRequest"
    );
}

#[tokio::test]
async fn reset_password_documents_the_token_rules_and_both_422_codes() {
    let document = document().await;

    let operation = &document["paths"]["/auth/reset-password"]["post"];

    assert_eq!(operation["operationId"], "resetPassword");
    assert!(operation["responses"]["204"].is_object());
    let description = operation["responses"]["422"]["description"]
        .as_str()
        .unwrap();
    assert!(description.contains("RESET_TOKEN_INVALID"));
    assert!(description.contains("PASSWORD_TOO_SHORT"));
    assert!(
        operation["description"]
            .as_str()
            .unwrap()
            .contains("sekali pakai")
    );
}

#[tokio::test]
async fn the_request_schemas_require_their_fields_and_bound_them() {
    let document = document().await;

    let forgot = schema(&document, "ForgotPasswordRequest");
    let reset = schema(&document, "ResetPasswordRequest");

    assert_eq!(forgot["required"], serde_json::json!(["email"]));
    let mut required: Vec<&str> = reset["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap())
        .collect();
    required.sort_unstable();
    assert_eq!(required, ["password", "token"]);
    assert_eq!(reset["properties"]["password"]["minLength"], 12);
    assert_eq!(reset["properties"]["password"]["maxLength"], 128);
    assert_eq!(reset["properties"]["token"]["minLength"], 43);
    assert_eq!(reset["properties"]["token"]["maxLength"], 43);
}

#[tokio::test]
async fn the_accepted_envelope_is_data_with_a_boolean() {
    let document = document().await;

    let envelope = schema(&document, "AcceptedEnvelope");
    let inner = schema(&document, "AcceptedResponse");

    assert_eq!(
        envelope["properties"]["data"]["$ref"],
        "#/components/schemas/AcceptedResponse"
    );
    assert_eq!(inner["properties"]["accepted"]["type"], "boolean");
}

#[tokio::test]
async fn delete_business_documents_the_confirmation_and_the_cleared_cookie() {
    let document = document().await;

    let operation = &document["paths"]["/business"]["delete"];

    assert_eq!(operation["operationId"], "deleteBusiness");
    assert_eq!(
        operation["security"][0]["cookieAuth"],
        serde_json::json!([])
    );
    assert!(operation["responses"]["204"]["headers"]["Set-Cookie"].is_object());
    assert!(
        operation["responses"]["422"]["description"]
            .as_str()
            .unwrap()
            .contains("CONFIRM_MISMATCH")
    );
    assert_eq!(
        schema(&document, "DeleteBusinessRequest")["required"],
        serde_json::json!(["confirmName"])
    );
    assert_eq!(
        operation["requestBody"]["content"]["application/json"]["example"],
        serde_json::json!({"confirmName": "Kopi Senja"})
    );
}

#[tokio::test]
async fn the_service_unavailable_response_documents_retry_after_for_every_operation() {
    let document = document().await;

    for (path, item) in document["paths"].as_object().unwrap() {
        for (method, operation) in item.as_object().unwrap() {
            if let Some(unavailable) = operation["responses"].get("503") {
                assert_eq!(
                    unavailable["headers"]["Retry-After"]["schema"]["type"], "integer",
                    "{method} {path}"
                );
            }
        }
    }
}

#[tokio::test]
async fn the_tags_describe_the_new_capabilities() {
    let document = document().await;

    let tags: Vec<String> = document["tags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tag| tag["description"].as_str().unwrap().to_lowercase())
        .collect();

    assert!(
        tags.iter()
            .any(|description| description.contains("atur ulang kata sandi"))
    );
    assert!(
        tags.iter()
            .any(|description| description.contains("penghapusan usaha"))
    );
}
