use serde_json::{Value, json};

use crate::matrix_table::Row;

const SIGNED_IN_READ: [u16; 9] = [401, 200, 200, 401, 401, 401, 200, 200, 200];
const SIGNED_IN_WRITE: [u16; 9] = [401, 200, 200, 401, 401, 401, 403, 403, 415];
const SIGNED_IN_CREATE: [u16; 9] = [401, 201, 201, 401, 401, 401, 403, 403, 415];
const OWNED_DELETE: [u16; 9] = [401, 204, 404, 401, 401, 401, 403, 403, 415];

fn menu_body() -> Value {
    json!({"name": "Teh Tarik", "price": 12000, "cost": 4000, "stock": 0, "shelfLifeDays": 1})
}

fn menu_change_body() -> Value {
    json!({"stock": 9})
}

fn sale_body() -> Value {
    json!({
        "date": "2026-12-17",
        "menuItemId": "5b2e91c4-6a0d-4f17-b3d8-2a9c7e15c0f1",
        "quantity": 2,
        "revenue": 48000
    })
}

fn preview_body() -> Value {
    json!({"fileName": "penjualan.csv", "contentBase64": "dGFuZ2dhbA=="})
}

fn import_body() -> Value {
    json!({"token": "token-pratinjau-contoh"})
}

fn weights_body() -> Value {
    json!({"preset": "untung"})
}

fn message_body() -> Value {
    json!({"message": "Bandingkan Coblong dan Lengkong"})
}

const fn row(
    method: &'static str,
    spec_path: &'static str,
    url: &'static str,
    body: Option<fn() -> Value>,
    expected: [u16; 9],
) -> Row {
    Row {
        method,
        spec_path,
        url,
        body,
        expected,
    }
}

const MENU_URL: &str = "/api/menu/5b2e91c4-6a0d-4f17-b3d8-2a9c7e15c0f1";
const SALE_URL: &str = "/api/sales/9d473a18-2c5b-4e62-8f90-6b1d4c285a1e";

pub const KITCHEN_ROWS: [Row; 17] = [
    row("get", "/menu", "/api/menu", None, SIGNED_IN_READ),
    row(
        "post",
        "/menu",
        "/api/menu",
        Some(menu_body),
        SIGNED_IN_CREATE,
    ),
    row(
        "patch",
        "/menu/{id}",
        MENU_URL,
        Some(menu_change_body),
        [401, 200, 404, 401, 401, 401, 403, 403, 415],
    ),
    row("delete", "/menu/{id}", MENU_URL, None, OWNED_DELETE),
    row("get", "/sales", "/api/sales", None, SIGNED_IN_READ),
    row(
        "post",
        "/sales",
        "/api/sales",
        Some(sale_body),
        [401, 201, 422, 401, 401, 401, 403, 403, 415],
    ),
    row("delete", "/sales/{id}", SALE_URL, None, OWNED_DELETE),
    row(
        "get",
        "/sales/duplicates",
        "/api/sales/duplicates",
        None,
        SIGNED_IN_READ,
    ),
    row(
        "post",
        "/sales/import/preview",
        "/api/sales/import/preview",
        Some(preview_body),
        SIGNED_IN_WRITE,
    ),
    row(
        "post",
        "/sales/import",
        "/api/sales/import",
        Some(import_body),
        [401, 200, 422, 401, 401, 401, 403, 403, 415],
    ),
    row(
        "get",
        "/production/weights",
        "/api/production/weights",
        None,
        SIGNED_IN_READ,
    ),
    row(
        "put",
        "/production/weights",
        "/api/production/weights",
        Some(weights_body),
        SIGNED_IN_WRITE,
    ),
    row(
        "get",
        "/production/priority",
        "/api/production/priority",
        None,
        SIGNED_IN_READ,
    ),
    row(
        "get",
        "/production/plan",
        "/api/production/plan",
        None,
        SIGNED_IN_READ,
    ),
    row(
        "post",
        "/production/plan",
        "/api/production/plan",
        None,
        [401, 201, 422, 401, 401, 401, 403, 403, 415],
    ),
    row(
        "post",
        "/sales/duplicates/removal-request",
        "/api/sales/duplicates/removal-request",
        None,
        [401, 422, 422, 401, 401, 401, 403, 403, 415],
    ),
    row(
        "post",
        "/assistant/messages",
        "/api/assistant/messages",
        Some(message_body),
        [200, 200, 200, 200, 200, 200, 403, 403, 415],
    ),
];
