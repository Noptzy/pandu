use serde_json::{Value, json};

const PASSWORD: &str = pandu_testkit::SAMPLE_PASSWORD;

pub const ACTORS: [&str; 9] = [
    "anonim",
    "pemilik",
    "pemilik lain",
    "cookie palsu",
    "cookie rusak",
    "cookie kedaluwarsa",
    "tanpa Origin",
    "Origin asing",
    "Content-Type salah",
];

pub struct Row {
    pub method: &'static str,
    pub spec_path: &'static str,
    pub url: &'static str,
    pub body: Option<fn() -> Value>,
    pub expected: [u16; 9],
}

fn register_body() -> Value {
    json!({
        "name": "Siti Aminah",
        "email": "siti@warung.id",
        "password": PASSWORD,
        "businessName": "Warung Siti"
    })
}

fn login_body() -> Value {
    json!({"email": "rani@kopisenja.id", "password": PASSWORD})
}

fn business_body() -> Value {
    json!({
        "name": "Kopi Senja",
        "stage": "baru",
        "areaId": null,
        "fnbType": "kopi",
        "customers": ["mahasiswa"],
        "priceRange": "menengah"
    })
}

fn forgot_body() -> Value {
    json!({"email": "rani@kopisenja.id"})
}

fn reset_body() -> Value {
    json!({"token": pandu_testkit::FakeTokenGenerator::reset(1).expose(), "password": PASSWORD})
}

fn delete_body() -> Value {
    json!({"confirmName": "Kopi Senja"})
}

const PUBLIC_READ: [u16; 9] = [200; 9];
const PUBLIC_WITHOUT_PROBE: [u16; 9] = [503; 9];

pub const ROWS: [Row; 17] = [
    Row {
        method: "get",
        spec_path: "/health",
        url: "/api/health",
        body: None,
        expected: PUBLIC_READ,
    },
    Row {
        method: "get",
        spec_path: "/readyz",
        url: "/api/readyz",
        body: None,
        expected: PUBLIC_WITHOUT_PROBE,
    },
    Row {
        method: "get",
        spec_path: "/areas",
        url: "/api/areas?profile=coffee",
        body: None,
        expected: PUBLIC_READ,
    },
    Row {
        method: "get",
        spec_path: "/areas/{id}",
        url: "/api/areas/1?profile=coffee",
        body: None,
        expected: PUBLIC_READ,
    },
    Row {
        method: "get",
        spec_path: "/areas/compare",
        url: "/api/areas/compare?ids=1,2&profile=coffee",
        body: None,
        expected: PUBLIC_READ,
    },
    Row {
        method: "get",
        spec_path: "/map/points",
        url: "/api/map/points",
        body: None,
        expected: PUBLIC_READ,
    },
    Row {
        method: "get",
        spec_path: "/map/areas",
        url: "/api/map/areas",
        body: None,
        expected: PUBLIC_READ,
    },
    Row {
        method: "post",
        spec_path: "/auth/register",
        url: "/api/auth/register",
        body: Some(register_body),
        expected: [201, 201, 201, 201, 201, 201, 403, 403, 415],
    },
    Row {
        method: "post",
        spec_path: "/auth/login",
        url: "/api/auth/login",
        body: Some(login_body),
        expected: [200, 200, 200, 200, 200, 200, 403, 403, 415],
    },
    Row {
        method: "post",
        spec_path: "/auth/logout",
        url: "/api/auth/logout",
        body: None,
        expected: [204, 204, 204, 204, 204, 204, 403, 403, 415],
    },
    Row {
        method: "post",
        spec_path: "/auth/activity",
        url: "/api/auth/activity",
        body: None,
        expected: [401, 204, 204, 401, 401, 401, 403, 403, 415],
    },
    Row {
        method: "get",
        spec_path: "/auth/me",
        url: "/api/auth/me",
        body: None,
        expected: [401, 200, 200, 401, 401, 401, 200, 200, 200],
    },
    Row {
        method: "get",
        spec_path: "/business",
        url: "/api/business",
        body: None,
        expected: [401, 200, 200, 401, 401, 401, 200, 200, 200],
    },
    Row {
        method: "put",
        spec_path: "/business",
        url: "/api/business",
        body: Some(business_body),
        expected: [401, 200, 200, 401, 401, 401, 403, 403, 415],
    },
    Row {
        method: "post",
        spec_path: "/auth/forgot-password",
        url: "/api/auth/forgot-password",
        body: Some(forgot_body),
        expected: [202, 202, 202, 202, 202, 202, 403, 403, 415],
    },
    Row {
        method: "post",
        spec_path: "/auth/reset-password",
        url: "/api/auth/reset-password",
        body: Some(reset_body),
        expected: [422, 422, 422, 422, 422, 422, 403, 403, 415],
    },
    Row {
        method: "delete",
        spec_path: "/business",
        url: "/api/business",
        body: Some(delete_body),
        expected: [401, 204, 422, 401, 401, 401, 403, 403, 415],
    },
];
