use serde_json::{Value, json};

fn record(status: &str, decided_at: &Value, decided_by: &Value) -> Value {
    json!({
        "id": "3f1c7a52-9d1e-4b86-a0c4-5e2f8b71d9a3",
        "kind": "save_watchlist",
        "status": status,
        "title": "Simpan Coblong ke daftar incaran",
        "description": "Coblong akan masuk daftar incaran untuk kedai kopi setelah kamu setuju",
        "details": [
            { "label": "Area", "value": "Coblong" },
            { "label": "Jenis usaha", "value": "Kedai kopi" },
            { "label": "Skor", "value": "54 dari 100" }
        ],
        "requestedAt": "2026-12-18T09:00:00Z",
        "decidedAt": decided_at,
        "decidedByName": decided_by
    })
}

fn decided(status: &str) -> Value {
    let at = json!("2026-12-18T09:05:00Z");
    let by = json!("Rani Lestari");
    json!({ "data": record(status, &at, &by) })
}

pub fn approved() -> Value {
    decided("approved")
}

pub fn rejected() -> Value {
    decided("rejected")
}

pub fn list() -> Value {
    json!({ "data": [record("pending", &Value::Null, &Value::Null)] })
}
