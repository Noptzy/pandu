use serde_json::{Value, json};

const MENU_ITEM_ID: &str = "0192f0c4-7b1e-7c3a-9d2f-4b6a1e8c5d10";

pub fn set_weights_request() -> Value {
    json!({ "preset": "untung" })
}

pub fn weights() -> Value {
    json!({
        "data": {
            "preset": "terlaris",
            "weights": {
                "jual": 35,
                "margin": 15,
                "tumbuh": 20,
                "putar": 15,
                "biaya": 5,
                "basi": 10
            }
        }
    })
}

pub fn priority() -> Value {
    json!({
        "data": {
            "planDate": "2026-12-17",
            "preset": "terlaris",
            "periodDays": 30,
            "salesRows": 214,
            "items": [{
                "rank": 1,
                "menuItemId": MENU_ITEM_ID,
                "name": "Cappuccino",
                "unit": "gelas",
                "score": 0.83,
                "contributions": [{
                    "criterion": "jual",
                    "label": "Rata-rata penjualan",
                    "weight": 35,
                    "contribution": 0.35
                }],
                "stock": 6,
                "dailySales": 34.0,
                "quantity": 32,
                "note": null
            }],
            "totalQuantity": 32
        }
    })
}

pub fn plan() -> Value {
    json!({
        "data": {
            "id": "0192f0c4-9c3d-7e5f-a021-6d8c3a0f7f32",
            "planDate": "2026-12-17",
            "approvedAt": "2026-12-16T12:30:00Z",
            "items": [{
                "menuItemId": MENU_ITEM_ID,
                "name": "Cappuccino",
                "unit": "gelas",
                "quantity": 32
            }],
            "totalQuantity": 32
        }
    })
}

pub fn plan_request() -> Value {
    json!({
        "data": {
            "id": "b4e2a7c9-5d10-4a6b-8f37-1c9e0a2d6b58",
            "kind": "save_production_plan",
            "status": "pending",
            "title": "Pakai rencana produksi Kamis, 17 Desember",
            "description": "Jumlah produksi untuk Kamis, 17 Desember disimpan setelah kamu setuju",
            "details": [
                { "label": "Menu dibuat", "value": "1 menu" },
                { "label": "Cappuccino", "value": "32 gelas" },
                { "label": "Total", "value": "32 porsi" }
            ],
            "requestedAt": "2026-12-16T12:00:00Z",
            "decidedAt": null,
            "decidedByName": null
        }
    })
}
