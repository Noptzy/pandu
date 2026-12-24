use pandu_infrastructure::config::variables::{
    API_ADDR, DATABASE_MAX_CONNECTIONS, DATABASE_URL, EMAIL_API_KEY, EMAIL_API_URL, EMAIL_FROM,
    EXPOSE_DOCS, GEMINI_API_KEY, LOG_FILTER, PUBLIC_ORIGIN, SEED_DIR, SMTP_URL, VALKEY_URL,
};

#[test]
fn variable_names_match_the_deploy_env_files() {
    assert_eq!(API_ADDR, "PANDU_API_ADDR");
    assert_eq!(DATABASE_URL, "DATABASE_URL");
    assert_eq!(DATABASE_MAX_CONNECTIONS, "DATABASE_MAX_CONNECTIONS");
    assert_eq!(VALKEY_URL, "VALKEY_URL");
    assert_eq!(PUBLIC_ORIGIN, "PANDU_PUBLIC_ORIGIN");
    assert_eq!(EXPOSE_DOCS, "PANDU_EXPOSE_DOCS");
    assert_eq!(SEED_DIR, "PANDU_SEED_DIR");
    assert_eq!(SMTP_URL, "SMTP_URL");
    assert_eq!(EMAIL_FROM, "EMAIL_FROM");
    assert_eq!(EMAIL_API_URL, "EMAIL_API_URL");
    assert_eq!(EMAIL_API_KEY, "EMAIL_API_KEY");
    assert_eq!(GEMINI_API_KEY, "GEMINI_API_KEY");
    assert_eq!(LOG_FILTER, "RUST_LOG");
}

#[test]
fn variable_names_are_unique() {
    let mut names = [
        API_ADDR,
        DATABASE_URL,
        DATABASE_MAX_CONNECTIONS,
        VALKEY_URL,
        PUBLIC_ORIGIN,
        EXPOSE_DOCS,
        SEED_DIR,
        SMTP_URL,
        EMAIL_FROM,
        EMAIL_API_URL,
        EMAIL_API_KEY,
        GEMINI_API_KEY,
        LOG_FILTER,
    ];
    names.sort_unstable();
    let total = names.len();
    let mut unique = names.to_vec();
    unique.dedup();

    assert_eq!(unique.len(), total);
}
