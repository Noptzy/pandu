use std::net::IpAddr;

use reqwest::Url;

const PRIVATE_SUFFIXES: [&str; 3] = [".localhost", ".internal", ".local"];

fn ip_of(host: &str) -> Option<IpAddr> {
    host.trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<IpAddr>()
        .ok()
        .map(|ip| ip.to_canonical())
}

#[must_use]
pub fn is_loopback_host(host: &str) -> bool {
    match ip_of(host) {
        Some(ip) => ip.is_loopback(),
        None => host.eq_ignore_ascii_case("localhost"),
    }
}

#[must_use]
pub fn is_private_host(host: &str) -> bool {
    match ip_of(host) {
        Some(IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        Some(IpAddr::V6(ip)) => {
            ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local()
        }
        None => is_private_name(&host.to_ascii_lowercase()),
    }
}

fn is_private_name(name: &str) -> bool {
    let single_label =
        !name.contains('.') && name.starts_with(|first: char| first.is_ascii_alphabetic());
    single_label || PRIVATE_SUFFIXES.iter().any(|suffix| name.ends_with(suffix))
}

#[must_use]
pub fn is_loopback_url(raw: &str) -> bool {
    Url::parse(raw).is_ok_and(|url| url.host_str().is_some_and(is_loopback_host))
}
