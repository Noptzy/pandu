use serde_json::{Value, json};

pub fn update_request() -> Value {
    json!({
        "name": "Kopi Senja",
        "stage": "jalan",
        "areaId": 12,
        "fnbType": "kopi",
        "customers": ["mahasiswa", "pekerja_kantor"],
        "priceRange": "menengah"
    })
}

pub fn business() -> Value {
    json!({
        "data": {
            "id": "b3a9e0d4-17c2-4f68-8d5a-90c7e1f2a634",
            "name": "Kopi Senja",
            "stage": "jalan",
            "areaId": 12,
            "fnbType": "kopi",
            "customers": ["mahasiswa", "pekerja_kantor"],
            "priceRange": "menengah",
            "onboarded": true
        }
    })
}

pub fn delete_request() -> Value {
    json!({ "confirmName": "Kopi Senja" })
}
