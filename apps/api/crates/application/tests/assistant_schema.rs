use pandu_application::assistant::tools::schema::{area_names, business_kind, declaration};
use serde_json::json;

#[test]
fn a_declaration_is_an_object_schema_with_required_fields() {
    let spec = declaration("nama", "keterangan", &json!({"a": {}}), &["a"]);

    assert_eq!(spec.name, "nama");
    assert_eq!(spec.description, "keterangan");
    assert_eq!(spec.parameters["type"], "object");
    assert_eq!(spec.parameters["required"], json!(["a"]));
    assert!(spec.parameters["properties"]["a"].is_object());
}

#[test]
fn shared_fields_describe_names_and_the_business_kind() {
    assert_eq!(area_names("x")["items"]["type"], "string");
    assert_eq!(business_kind()["enum"], json!(["kopi", "makan"]));
}
