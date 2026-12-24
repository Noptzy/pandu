use std::{
    net::SocketAddr,
    num::{NonZeroU32, NonZeroUsize},
    path::PathBuf,
};

use super::{
    mail_host::is_loopback_url,
    secret::Secret,
    value_syntax::{is_email, is_origin, is_url},
};

const MAX_HASHING_SLOTS: usize = 64;
const MAX_DATABASE_CONNECTIONS: u32 = 100;

pub fn addr(raw: &str) -> Result<SocketAddr, &'static str> {
    raw.parse().map_err(|_| "must look like 127.0.0.1:8080")
}

pub fn flag(raw: &str) -> Result<bool, &'static str> {
    match raw {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err("must be true or false"),
    }
}

pub fn slots(raw: &str) -> Result<NonZeroUsize, &'static str> {
    raw.parse::<NonZeroUsize>()
        .ok()
        .filter(|slots| slots.get() <= MAX_HASHING_SLOTS)
        .ok_or("must be a whole number from 1 to 64")
}

pub fn connections(raw: &str) -> Result<NonZeroU32, &'static str> {
    raw.parse::<NonZeroU32>()
        .ok()
        .filter(|count| count.get() <= MAX_DATABASE_CONNECTIONS)
        .ok_or("must be a whole number from 1 to 100")
}

pub fn directives(raw: &str) -> Result<String, &'static str> {
    Ok(raw.to_owned())
}

pub fn directory(raw: &str) -> Result<PathBuf, &'static str> {
    Ok(PathBuf::from(raw))
}

pub fn database_url(raw: &str) -> Result<Secret, &'static str> {
    secret_url(
        raw,
        &["postgres", "postgresql"],
        "must be a postgres:// URL with a host",
    )
}

pub fn valkey_url(raw: &str) -> Result<Secret, &'static str> {
    secret_url(
        raw,
        &["redis", "rediss"],
        "must be a redis:// URL with a host",
    )
}

pub fn smtp_url(raw: &str) -> Result<Secret, &'static str> {
    let authority = raw
        .split_once("://")
        .and_then(|(_, rest)| rest.split(['/', '?', '#']).next())
        .unwrap_or_default();
    if authority.contains('@') {
        return Err("must be smtp://host:port without a username or password");
    }
    secret_url(raw, &["smtp"], "must be a smtp://host:port URL with a host")
}

pub fn email_api_url(raw: &str) -> Result<Secret, &'static str> {
    const EXPECTED: &str = "must be an https:// URL with a host (http:// only for loopback)";
    let url = secret_url(raw, &["https", "http"], EXPECTED)?;
    if raw.starts_with("https://") || is_loopback_url(raw) {
        Ok(url)
    } else {
        Err(EXPECTED)
    }
}

pub fn api_key(raw: &str) -> Result<Secret, &'static str> {
    if raw.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
        Err("must not contain spaces or control characters")
    } else {
        Ok(Secret::new(raw))
    }
}

pub fn models(raw: &str) -> Result<Vec<String>, &'static str> {
    let names: Vec<String> = raw
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect();
    let plain = |name: &String| {
        name.chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '.' | '_'))
    };
    if names.is_empty() || !names.iter().all(plain) {
        return Err("must be model names such as gemini-3.8-flash, separated by commas");
    }
    Ok(names)
}

pub fn origin(raw: &str) -> Result<String, &'static str> {
    if is_origin(raw) {
        Ok(raw.to_owned())
    } else {
        Err("must be an origin such as http://localhost:5180, without a path")
    }
}

pub fn email(raw: &str) -> Result<String, &'static str> {
    if is_email(raw) {
        Ok(raw.to_owned())
    } else {
        Err("must be an email address such as noreply@pandu.id")
    }
}

fn secret_url(raw: &str, schemes: &[&str], expected: &'static str) -> Result<Secret, &'static str> {
    if is_url(raw, schemes) {
        Ok(Secret::new(raw))
    } else {
        Err(expected)
    }
}
