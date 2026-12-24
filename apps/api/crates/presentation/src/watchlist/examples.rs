use serde_json::{Value, json};

fn item() -> Value {
    json!({
        "id": "8a4d2c61-7b0f-4e39-95a8-1c6f3d20e7b4",
        "areaId": 15,
        "areaName": "Kiaracondong",
        "profile": "kopi",
        "score": 70,
        "rank": 1,
        "verdict": "promising",
        "note": "Dekat kampus",
        "savedBy": "owner",
        "savedByName": "Rani Lestari",
        "createdAt": "2026-12-18T09:00:00Z"
    })
}

pub fn add_request() -> Value {
    json!({ "areaId": 15, "profile": "kopi", "note": "Dekat kampus" })
}

pub fn created() -> Value {
    json!({ "data": item() })
}

pub fn list() -> Value {
    json!({ "data": [item()] })
}
