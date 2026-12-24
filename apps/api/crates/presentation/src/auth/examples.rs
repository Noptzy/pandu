use serde_json::{Value, json};

pub fn register_request() -> Value {
    json!({
        "name": "Rani Lestari",
        "email": "rani@kopisenja.id",
        "password": "kata-sandi-panjang",
        "businessName": "Kopi Senja"
    })
}

pub fn login_request() -> Value {
    json!({
        "email": "rani@kopisenja.id",
        "password": "kata-sandi-panjang"
    })
}

pub fn current_user() -> Value {
    json!({
        "data": {
            "user": {
                "id": "6f1d2c9e-8a47-4b5e-9c3d-2e7a41b0f5d8",
                "name": "Rani Lestari",
                "firstName": "Rani",
                "email": "rani@kopisenja.id"
            },
            "business": {
                "id": "b3a9e0d4-17c2-4f68-8d5a-90c7e1f2a634",
                "name": "Kopi Senja"
            },
            "onboarded": false
        }
    })
}

pub fn forgot_password_request() -> Value {
    json!({ "email": "rani@kopisenja.id" })
}

pub fn reset_password_request() -> Value {
    json!({
        "token": "q3Zk0y8mY5nB1cR7vH2sT9wLxA4dE6fGhJ-uIoP_NMw",
        "password": "kata-sandi-baru-panjang"
    })
}

pub fn accepted() -> Value {
    json!({ "data": { "accepted": true } })
}
