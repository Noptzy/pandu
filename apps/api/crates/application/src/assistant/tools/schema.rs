use serde_json::{Value, json};

use crate::assistant::model::ToolDeclaration;

#[must_use]
pub fn declaration(
    name: &str,
    description: &str,
    properties: &Value,
    required: &[&str],
) -> ToolDeclaration {
    ToolDeclaration {
        name: name.to_owned(),
        description: description.to_owned(),
        parameters: json!({
            "type": "object",
            "properties": properties,
            "required": required,
        }),
    }
}

#[must_use]
pub fn area_names(description: &str) -> Value {
    json!({ "type": "array", "items": { "type": "string" }, "description": description })
}

#[must_use]
pub fn business_kind() -> Value {
    json!({
        "type": "string",
        "enum": ["kopi", "makan"],
        "description": "Jenis usaha: kopi untuk kedai kopi, makan untuk warung makan.",
    })
}
