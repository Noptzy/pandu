use std::process::{Command, Output};

const VARIABLES: [&str; 7] = [
    "DATABASE_URL",
    "PANDU_PUBLIC_ORIGIN",
    "SMTP_URL",
    "EMAIL_API_URL",
    "EMAIL_API_KEY",
    "EMAIL_ALLOW_PLAIN_SMTP",
    "EMAIL_FROM",
];

fn run_with(values: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pandu-worker"));
    for name in VARIABLES {
        command.env_remove(name);
    }
    command
        .envs(values.iter().copied())
        .output()
        .expect("binary starts")
}

#[test]
fn it_exits_naming_every_missing_variable_at_once() {
    let output = run_with(&[]);
    let message = String::from_utf8_lossy(&output.stderr);

    assert_eq!(output.status.code(), Some(1));
    for name in ["DATABASE_URL", "PANDU_PUBLIC_ORIGIN", "EMAIL_FROM"] {
        assert!(message.contains(name), "{name}");
    }
}

#[test]
fn an_unreachable_database_ends_it_without_leaking_the_password() {
    let output = run_with(&[
        (
            "DATABASE_URL",
            "postgres://pandu:leaky-db-password@127.0.0.1:1/pandu",
        ),
        ("PANDU_PUBLIC_ORIGIN", "http://localhost:5180"),
        ("SMTP_URL", "smtp://127.0.0.1:1025"),
        ("EMAIL_FROM", "noreply@pandu.local"),
    ]);

    assert_eq!(output.status.code(), Some(1));
    let printed = [output.stdout, output.stderr].concat();
    let printed = String::from_utf8_lossy(&printed);
    assert!(printed.contains("127.0.0.1:1"));
    assert!(!printed.contains("leaky-db-password"));
}
