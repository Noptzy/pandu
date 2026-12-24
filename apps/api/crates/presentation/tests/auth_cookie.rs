use axum::http::{HeaderMap, HeaderValue, header::COOKIE};
use pandu_domain::session::SessionToken;
use pandu_presentation::auth::cookie::{
    SESSION_COOKIE, SESSION_COOKIE_MAX_AGE_SECONDS, cleared_cookie, read_session_token,
    session_cookie,
};

fn token() -> SessionToken {
    SessionToken::parse(&"t".repeat(43)).unwrap()
}

fn headers(values: &[&str]) -> HeaderMap {
    let mut headers = HeaderMap::new();
    for value in values {
        headers.append(COOKIE, HeaderValue::from_str(value).unwrap());
    }
    headers
}

#[test]
fn the_cookie_is_httponly_lax_site_wide_and_lives_twelve_hours() {
    let cookie = session_cookie(&token(), true);

    let text = cookie.to_str().unwrap();
    assert_eq!(SESSION_COOKIE, "pandu_session");
    assert_eq!(SESSION_COOKIE_MAX_AGE_SECONDS, 43_200);
    assert!(text.starts_with(&format!("pandu_session={}; ", "t".repeat(43))));
    for attribute in [
        "Max-Age=43200",
        "Path=/",
        "HttpOnly",
        "SameSite=Lax",
        "Secure",
    ] {
        assert!(text.contains(attribute), "{attribute}");
    }
    assert!(!text.contains("Domain"));
}

#[test]
fn the_secure_attribute_follows_the_setting_and_nothing_else_changes() {
    let secure = session_cookie(&token(), true);
    let plain = session_cookie(&token(), false);

    assert!(plain.to_str().unwrap().contains("HttpOnly"));
    assert!(!plain.to_str().unwrap().contains("Secure"));
    assert_eq!(
        secure.to_str().unwrap().replace("; Secure", ""),
        plain.to_str().unwrap()
    );
}

#[test]
fn the_cleared_cookie_has_no_value_and_expires_at_once() {
    for secure in [true, false] {
        let text = cleared_cookie(secure).to_str().unwrap().to_owned();

        assert!(text.starts_with("pandu_session=; Max-Age=0; "));
        assert!(text.contains("HttpOnly") && text.contains("Path=/"));
        assert_eq!(text.contains("Secure"), secure);
    }
}

#[test]
fn reads_the_token_from_a_cookie_among_others_in_one_or_many_headers() {
    let cookie = format!("pandu_session={}", "t".repeat(43));

    for lines in [
        vec![cookie.clone()],
        vec![format!("a=1; {cookie}; b=2")],
        vec!["a=1".to_owned(), cookie.clone()],
        vec![format!("a=1;{cookie}")],
    ] {
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();

        assert_eq!(
            read_session_token(&headers(&refs)),
            Some(token()),
            "{lines:?}"
        );
    }
}

#[test]
fn anything_that_is_not_a_well_formed_session_cookie_reads_as_none() {
    for value in [
        "",
        "pandu_session=",
        "pandu_session",
        "pandu_session=pendek",
        &format!("pandu_session={}", "t".repeat(44)),
        &format!("pandu_session={}!", "t".repeat(42)),
        &format!("Pandu_Session={}", "t".repeat(43)),
        &format!("xpandu_session={}", "t".repeat(43)),
        &format!("pandu_session ={}", "t".repeat(43)),
        &format!("pandu_session=\"{}\"", "t".repeat(41)),
        "lain=1; juga=2",
    ] {
        assert_eq!(read_session_token(&headers(&[value])), None, "{value:?}");
    }
    assert_eq!(read_session_token(&HeaderMap::new()), None);
}

#[test]
fn a_cookie_header_that_is_not_text_is_ignored() {
    let mut headers = HeaderMap::new();
    headers.append(COOKIE, HeaderValue::from_bytes(&[0xff, 0xfe]).unwrap());

    assert_eq!(read_session_token(&headers), None);
}
