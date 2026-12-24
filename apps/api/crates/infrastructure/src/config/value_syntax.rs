use std::net::Ipv6Addr;

const FORBIDDEN_IN_LOCAL_PART: &str = "<>()[]\\,;:\"";

#[must_use]
pub fn is_url(raw: &str, schemes: &[&str]) -> bool {
    let Some((scheme, rest)) = raw.split_once("://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host_and_port = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host_and_port)| host_and_port);
    schemes.contains(&scheme)
        && !rest.chars().any(|ch| ch.is_whitespace() || ch.is_control())
        && is_host_and_port(host_and_port)
}

#[must_use]
pub fn is_origin(raw: &str) -> bool {
    raw.strip_prefix("https://")
        .or_else(|| raw.strip_prefix("http://"))
        .is_some_and(is_host_and_port)
}

#[must_use]
pub fn is_email(raw: &str) -> bool {
    let Some((local, domain)) = raw.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && local
            .chars()
            .all(|ch| ch.is_ascii_graphic() && !FORBIDDEN_IN_LOCAL_PART.contains(ch))
        && is_host(domain)
}

#[must_use]
pub fn is_host_and_port(value: &str) -> bool {
    match value.strip_prefix('[') {
        Some(bracketed) => is_ipv6_and_port(bracketed),
        None => match value.rsplit_once(':') {
            Some((host, port)) => is_host(host) && is_port(port),
            None => is_host(value),
        },
    }
}

fn is_ipv6_and_port(bracketed: &str) -> bool {
    let Some((host, after)) = bracketed.split_once(']') else {
        return false;
    };
    host.parse::<Ipv6Addr>().is_ok()
        && (after.is_empty() || after.strip_prefix(':').is_some_and(is_port))
}

fn is_host(host: &str) -> bool {
    !host.is_empty()
        && host
            .split('.')
            .all(|label| !label.is_empty() && label.chars().all(is_label_char))
}

fn is_label_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '-' || ch == '_'
}

fn is_port(port: &str) -> bool {
    !port.is_empty()
        && port.chars().all(|ch| ch.is_ascii_digit())
        && port.parse::<u16>().is_ok_and(|number| number > 0)
}
