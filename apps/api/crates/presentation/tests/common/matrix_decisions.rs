use serde_json::{Value, json};

use crate::matrix_table::Row;

const SIGNED_IN_READ: [u16; 9] = [401, 200, 200, 401, 401, 401, 200, 200, 200];
const OWNED_DECISION: [u16; 9] = [401, 200, 404, 401, 401, 401, 403, 403, 415];

fn watchlist_body() -> Value {
    json!({"areaId": 2, "profile": "kopi"})
}

pub const DECISION_ROWS: [Row; 8] = [
    Row {
        method: "get",
        spec_path: "/assistant/conversations",
        url: "/api/assistant/conversations",
        body: None,
        expected: SIGNED_IN_READ,
    },
    Row {
        method: "get",
        spec_path: "/assistant/conversations/{id}",
        url: "/api/assistant/conversations/3f1c7a52-9d1e-4b86-a0c4-5e2f8b71d9a3",
        body: None,
        expected: [401, 404, 404, 401, 401, 401, 404, 404, 404],
    },
    Row {
        method: "get",
        spec_path: "/approvals",
        url: "/api/approvals",
        body: None,
        expected: SIGNED_IN_READ,
    },
    Row {
        method: "post",
        spec_path: "/approvals/{id}/approve",
        url: "/api/approvals/3f1c7a52-9d1e-4b86-a0c4-5e2f8b71d9a3/approve",
        body: None,
        expected: OWNED_DECISION,
    },
    Row {
        method: "post",
        spec_path: "/approvals/{id}/reject",
        url: "/api/approvals/3f1c7a52-9d1e-4b86-a0c4-5e2f8b71d9a3/reject",
        body: None,
        expected: OWNED_DECISION,
    },
    Row {
        method: "get",
        spec_path: "/watchlist",
        url: "/api/watchlist",
        body: None,
        expected: SIGNED_IN_READ,
    },
    Row {
        method: "post",
        spec_path: "/watchlist",
        url: "/api/watchlist",
        body: Some(watchlist_body),
        expected: [401, 201, 201, 401, 401, 401, 403, 403, 415],
    },
    Row {
        method: "delete",
        spec_path: "/watchlist/{id}",
        url: "/api/watchlist/8a4d2c61-7b0f-4e39-95a8-1c6f3d20e7b4",
        body: None,
        expected: [401, 204, 404, 401, 401, 401, 403, 403, 415],
    },
];
