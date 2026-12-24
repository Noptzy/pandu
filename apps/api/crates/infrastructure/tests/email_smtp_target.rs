use pandu_infrastructure::email::smtp_target::{DEFAULT_SMTP_PORT, SmtpTarget};

fn parsed(url: &str) -> (String, u16) {
    let target = SmtpTarget::parse(url).unwrap_or_else(|| panic!("{url} should parse"));
    (target.host, target.port)
}

#[test]
fn a_host_without_a_port_uses_the_default_smtp_port() {
    assert_eq!(
        parsed("smtp://mail.internal"),
        ("mail.internal".to_owned(), DEFAULT_SMTP_PORT)
    );
    assert_eq!(DEFAULT_SMTP_PORT, 25);
}

#[test]
fn host_and_port_are_split_for_names_and_addresses() {
    assert_eq!(
        parsed("smtp://127.0.0.1:1026"),
        ("127.0.0.1".to_owned(), 1026)
    );
    assert_eq!(parsed("smtp://mailpit:1025"), ("mailpit".to_owned(), 1025));
}

#[test]
fn a_bracketed_ipv6_address_keeps_its_colons_in_the_host() {
    assert_eq!(parsed("smtp://[::1]:1025"), ("::1".to_owned(), 1025));
    assert_eq!(
        parsed("smtp://[::1]"),
        ("::1".to_owned(), DEFAULT_SMTP_PORT)
    );
}

#[test]
fn anything_after_the_authority_is_ignored() {
    assert_eq!(
        parsed("smtp://mail:2525/path?x=1#y"),
        ("mail".to_owned(), 2525)
    );
    assert_eq!(
        parsed("smtp://mail?x=a@b"),
        ("mail".to_owned(), DEFAULT_SMTP_PORT)
    );
}

#[test]
fn other_schemes_empty_hosts_and_bad_ports_are_refused() {
    for url in [
        "",
        "smtps://mail:465",
        "http://mail:25",
        "mail:25",
        "smtp://",
        "smtp://:25",
        "smtp://mail:",
        "smtp://mail:abc",
        "smtp://mail:99999",
        "smtp://mail:-1",
        "smtp://[::1",
        "smtp://[::1]x",
    ] {
        assert_eq!(SmtpTarget::parse(url), None, "{url}");
    }
}
