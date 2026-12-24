use pandu_domain::session::SessionToken;

use super::digest::sha256_hex;

pub const SESSION_KEY_PREFIX: &str = "pandu:session:v2:";

#[must_use]
pub fn token_digest(token: &SessionToken) -> String {
    sha256_hex(token.expose())
}

#[must_use]
pub fn session_key(digest: &str) -> String {
    format!("{SESSION_KEY_PREFIX}{digest}")
}
