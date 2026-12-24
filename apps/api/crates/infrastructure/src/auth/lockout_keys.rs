use pandu_domain::user::Email;

use super::digest::sha256_hex;

const PREFIX: &str = "pandu:lockout:v2";

#[must_use]
pub fn digest_of(client: &str) -> String {
    sha256_hex(client)
}

#[must_use]
pub fn account_failures_key(email: &Email) -> String {
    format!("{PREFIX}:failures:{}", sha256_hex(email.normalized()))
}

#[must_use]
pub fn account_lock_key(email: &Email) -> String {
    format!("{PREFIX}:lock:{}", sha256_hex(email.normalized()))
}

#[must_use]
pub fn client_index_key(email: &Email) -> String {
    format!("{PREFIX}:clients:{}", sha256_hex(email.normalized()))
}

#[must_use]
pub fn failures_prefix(email: &Email) -> String {
    format!("{}:", account_failures_key(email))
}

#[must_use]
pub fn lock_prefix(email: &Email) -> String {
    format!("{}:", account_lock_key(email))
}

#[must_use]
pub fn client_failures_key(email: &Email, client: &str) -> String {
    format!("{}{}", failures_prefix(email), digest_of(client))
}

#[must_use]
pub fn client_lock_key(email: &Email, client: &str) -> String {
    format!("{}{}", lock_prefix(email), digest_of(client))
}
