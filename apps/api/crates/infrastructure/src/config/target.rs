use super::value_syntax::is_host_and_port;

const UNKNOWN_TARGET: &str = "alamat tidak diketahui";
const AUTHORITY_END: [char; 3] = ['/', '?', '#'];

#[must_use]
pub fn connection_target(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let target = match standard_target(rest).filter(|candidate| is_host_and_port(candidate)) {
        Some(_) if at_sign_is_ambiguous(rest) => "",
        Some(candidate) => candidate,
        None => after_last_at_sign(rest),
    };
    if target.is_empty() {
        UNKNOWN_TARGET.to_owned()
    } else {
        target.to_owned()
    }
}

fn standard_target(rest: &str) -> Option<&str> {
    let authority = rest.split(AUTHORITY_END).next()?;
    Some(
        authority
            .rsplit_once('@')
            .map_or(authority, |(_, host)| host),
    )
}

fn at_sign_is_ambiguous(rest: &str) -> bool {
    let tail = rest.find(AUTHORITY_END).map_or("", |end| &rest[end..]);
    tail.split_once('@').is_some_and(|(before, _)| {
        !before
            .split_once('?')
            .is_some_and(|(_, query)| query.contains('='))
    })
}

fn after_last_at_sign(rest: &str) -> &str {
    let without_credentials = rest.rsplit_once('@').map_or(rest, |(_, host)| host);
    without_credentials
        .split(AUTHORITY_END)
        .next()
        .unwrap_or_default()
}
