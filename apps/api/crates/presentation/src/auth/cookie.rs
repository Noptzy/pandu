use axum::http::{HeaderMap, HeaderValue, header::COOKIE};
use pandu_domain::session::SessionToken;

pub const SESSION_COOKIE: &str = "pandu_session";
pub const SESSION_COOKIE_MAX_AGE_SECONDS: i64 = 12 * 60 * 60;
const MAX_CANDIDATES: usize = 4;

fn attributes(secure: bool) -> &'static str {
    if secure {
        "Path=/; HttpOnly; SameSite=Lax; Secure"
    } else {
        "Path=/; HttpOnly; SameSite=Lax"
    }
}

fn header_value(text: &str) -> HeaderValue {
    HeaderValue::from_str(text).unwrap_or_else(|_| HeaderValue::from_static(""))
}

#[must_use]
pub fn session_cookie(token: &SessionToken, secure: bool) -> HeaderValue {
    header_value(&format!(
        "{SESSION_COOKIE}={}; Max-Age={SESSION_COOKIE_MAX_AGE_SECONDS}; {}",
        token.expose(),
        attributes(secure)
    ))
}

#[must_use]
pub fn cleared_cookie(secure: bool) -> HeaderValue {
    header_value(&format!(
        "{SESSION_COOKIE}=; Max-Age=0; {}",
        attributes(secure)
    ))
}

#[must_use]
pub fn read_session_tokens(headers: &HeaderMap) -> Vec<SessionToken> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|line| line.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .filter(|(name, _)| *name == SESSION_COOKIE)
        .filter_map(|(_, value)| SessionToken::parse(value))
        .take(MAX_CANDIDATES)
        .collect()
}

#[must_use]
pub fn read_session_token(headers: &HeaderMap) -> Option<SessionToken> {
    read_session_tokens(headers).into_iter().next()
}
