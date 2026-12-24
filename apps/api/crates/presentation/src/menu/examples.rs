use serde_json::{Value, json};

const MENU_ITEM_ID: &str = "0192f0c4-7b1e-7c3a-9d2f-4b6a1e8c5d10";

pub fn create_request() -> Value {
    json!({
        "name": "Cappuccino",
        "category": "minuman",
        "price": 24000,
        "cost": 8500,
        "stock": 6,
        "shelfLifeDays": 1,
        "unit": "gelas"
    })
}

pub fn update_request() -> Value {
    json!({ "stock": 4, "cost": 9000 })
}

fn item() -> Value {
    json!({
        "id": MENU_ITEM_ID,
        "name": "Cappuccino",
        "category": "minuman",
        "price": 24000,
        "cost": 8500,
        "stock": 6,
        "shelfLifeDays": 1,
        "unit": "gelas",
        "salesCount": 30,
        "dailySales": 34.0,
        "createdAt": "2026-12-01T02:00:00Z",
        "updatedAt": "2026-12-15T02:00:00Z"
    })
}

pub fn menu_item() -> Value {
    json!({ "data": item() })
}

pub fn menu_list() -> Value {
    json!({
        "data": [item()],
        "meta": {
            "page": 1,
            "pageSize": 10,
            "totalPages": 1,
            "totalItems": 1,
            "isTotalExact": true,
            "hasNext": false
        }
    })
}
