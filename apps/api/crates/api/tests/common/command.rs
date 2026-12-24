use std::process::Command;

const BINARY: &str = env!("CARGO_BIN_EXE_pandu-api");

const VARIABLES: [(&str, &str); 9] = [
    ("PANDU_API_ADDR", "127.0.0.1:8080"),
    (
        "DATABASE_URL",
        "postgres://pandu:test-db-secret@127.0.0.1:5432/pandu",
    ),
    ("VALKEY_URL", "redis://:test-cache-secret@127.0.0.1:6379"),
    ("PANDU_PUBLIC_ORIGIN", "http://localhost:5180"),
    ("PANDU_EXPOSE_DOCS", "true"),
    ("SMTP_URL", "smtp://127.0.0.1:1025"),
    ("EMAIL_FROM", "noreply@pandu.local"),
    ("GEMINI_API_KEY", ""),
    ("RUST_LOG", "info"),
];

pub fn command(overrides: &[(&str, Option<&str>)]) -> Command {
    let mut command = Command::new(BINARY);
    for (name, value) in VARIABLES {
        command.env(name, value);
    }
    for (name, value) in overrides {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
    command
}
