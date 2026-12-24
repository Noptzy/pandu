use std::collections::HashMap;

pub const VALID: [(&str, &str); 11] = [
    ("PANDU_API_ADDR", "127.0.0.1:8080"),
    (
        "DATABASE_URL",
        "postgres://pandu:db-secret@127.0.0.1:5432/pandu",
    ),
    ("VALKEY_URL", "redis://:cache-secret@127.0.0.1:6379"),
    ("PANDU_PUBLIC_ORIGIN", "http://localhost:5180"),
    ("PANDU_EXPOSE_DOCS", "true"),
    ("PANDU_COOKIE_SECURE", "false"),
    ("PASSWORD_HASHING_SLOTS", "2"),
    ("SMTP_URL", "smtp://127.0.0.1:1025"),
    ("EMAIL_FROM", "noreply@pandu.local"),
    ("GEMINI_API_KEY", "gemini-secret"),
    ("RUST_LOG", "debug"),
];

pub fn valid_env() -> HashMap<String, String> {
    VALID
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

pub fn env_with(name: &str, value: &str) -> HashMap<String, String> {
    let mut env = valid_env();
    env.insert(name.to_owned(), value.to_owned());
    env
}
