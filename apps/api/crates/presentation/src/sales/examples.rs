use serde_json::{Value, json};

const SALE_ID: &str = "0192f0c4-8a2f-7d4b-8e10-5c7b2f9d6e21";
const MENU_ITEM_ID: &str = "0192f0c4-7b1e-7c3a-9d2f-4b6a1e8c5d10";

pub fn create_request() -> Value {
    json!({
        "date": "2026-12-16",
        "menuItemId": MENU_ITEM_ID,
        "quantity": 12,
        "revenue": 288_000
    })
}

fn record() -> Value {
    json!({
        "id": SALE_ID,
        "date": "2026-12-16",
        "menuItemId": MENU_ITEM_ID,
        "productName": "Cappuccino",
        "quantity": 12,
        "revenue": 288_000,
        "createdAt": "2026-12-16T12:00:00Z"
    })
}

pub fn sale() -> Value {
    json!({ "data": record() })
}

pub fn sale_list() -> Value {
    json!({
        "data": [record()],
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

pub fn duplicates() -> Value {
    json!({ "data": { "count": 1, "rows": [record()] } })
}

pub fn preview_request() -> Value {
    json!({
        "fileName": "penjualan.csv",
        "contentBase64": "dGFuZ2dhbCxwcm9kdWssanVtbGFoLHBlbmRhcGF0YW4K"
    })
}

pub fn preview() -> Value {
    json!({
        "data": {
            "token": "Qm9yZWQtdG9rZW4tZXhhbXBsZS1vbmx5LW5vdC1yZWFs",
            "rows": [{
                "line": 2,
                "date": "2026-12-16",
                "productName": "Cappuccino",
                "quantity": 12,
                "revenue": 288_000,
                "status": "valid",
                "reason": null
            }],
            "summary": { "total": 1, "valid": 1, "invalid": 0, "duplicate": 0 },
            "expiresAt": "2026-12-16T12:15:00Z"
        }
    })
}

pub fn commit_request() -> Value {
    json!({ "token": "Qm9yZWQtdG9rZW4tZXhhbXBsZS1vbmx5LW5vdC1yZWFs" })
}

pub fn imported() -> Value {
    json!({ "data": { "imported": 42 } })
}

pub fn removal_request() -> Value {
    json!({
        "data": {
            "id": "7c1d9a40-2b6e-4f83-9a15-0d3e6b8c4f21",
            "kind": "delete_duplicate_sales",
            "status": "pending",
            "title": "Hapus 1 baris penjualan ganda",
            "description": "Baris yang tercatat lebih dari sekali dihapus setelah kamu setuju. Satu baris dari tiap penjualan tetap disimpan.",
            "details": [
                { "label": "Cappuccino, 16 Desember 2026", "value": "1 baris dihapus (terjual 12, Rp288.000)" },
                { "label": "Total dihapus", "value": "1 baris" }
            ],
            "requestedAt": "2026-12-16T12:00:00Z",
            "decidedAt": null,
            "decidedByName": null
        }
    })
}
