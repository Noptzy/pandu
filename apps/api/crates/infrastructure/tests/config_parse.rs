use std::path::PathBuf;

use pandu_infrastructure::config::parse;

#[test]
fn addr_accepts_ipv4_and_ipv6_socket_addresses() {
    assert_eq!(
        parse::addr("127.0.0.1:8080").unwrap(),
        "127.0.0.1:8080".parse().unwrap()
    );
    assert_eq!(
        parse::addr("[::1]:9000").unwrap(),
        "[::1]:9000".parse().unwrap()
    );
}

#[test]
fn addr_rejects_missing_ports_host_names_and_padding() {
    for value in [
        "127.0.0.1",
        "localhost:80",
        "127.0.0.1:70000",
        " 1.1.1.1:80",
        "",
    ] {
        assert!(parse::addr(value).is_err(), "{value}");
    }
}

#[test]
fn flag_accepts_exactly_true_and_false() {
    assert_eq!(parse::flag("true"), Ok(true));
    assert_eq!(parse::flag("false"), Ok(false));
}

#[test]
fn flag_rejects_every_other_spelling() {
    for value in ["", "TRUE", "False", "1", "0", "yes", "no", "true "] {
        assert_eq!(parse::flag(value), Err("must be true or false"), "{value}");
    }
}

#[test]
fn directives_and_directory_keep_the_text_as_given() {
    assert_eq!(
        parse::directives("warn,pandu_api=debug").unwrap(),
        "warn,pandu_api=debug"
    );
    assert_eq!(
        parse::directory("crates/bootstrap/seed").unwrap(),
        PathBuf::from("crates/bootstrap/seed")
    );
}

#[test]
fn database_url_accepts_both_postgres_schemes_only() {
    assert!(parse::database_url("postgres://u:p@127.0.0.1:5432/db").is_ok());
    assert!(parse::database_url("postgresql://127.0.0.1/db").is_ok());
    assert!(parse::database_url("mysql://127.0.0.1/db").is_err());
    assert!(parse::database_url("postgres://").is_err());
}

#[test]
fn valkey_url_accepts_plain_and_tls_redis_schemes_only() {
    assert!(parse::valkey_url("redis://:p@127.0.0.1:6379").is_ok());
    assert!(parse::valkey_url("rediss://cache.internal:6380").is_ok());
    assert!(parse::valkey_url("valkey://127.0.0.1").is_err());
    assert!(parse::valkey_url("redis://127.0.0.1:0").is_err());
}

#[test]
fn smtp_url_accepts_the_plain_smtp_scheme_without_credentials_only() {
    assert!(parse::smtp_url("smtp://127.0.0.1:1025").is_ok());
    assert!(parse::smtp_url("smtp://mail.internal").is_ok());
    assert!(parse::smtp_url("smtps://mail.internal:465").is_err());
    assert!(parse::smtp_url("smtp://user:pass@mail.internal:25").is_err());
    assert!(parse::smtp_url("smtp://mail.internal:25/?x=a@b").is_ok());
    assert!(parse::smtp_url("http://127.0.0.1:1025").is_err());
    assert!(parse::smtp_url("smtp://:1025").is_err());
}

#[test]
fn url_parsers_keep_the_value_secret_in_debug_output() {
    let printed = format!(
        "{:?}",
        parse::database_url("postgres://u:hunter2@h/db").unwrap()
    );

    assert!(!printed.contains("hunter2"));
}

#[test]
fn origin_accepts_scheme_host_and_port_only() {
    assert_eq!(
        parse::origin("http://localhost:5180").unwrap(),
        "http://localhost:5180"
    );
    assert!(parse::origin("http://localhost:5180/").is_err());
    assert!(parse::origin("localhost").is_err());
}

#[test]
fn email_accepts_a_bare_address_only() {
    assert_eq!(
        parse::email("noreply@pandu.id").unwrap(),
        "noreply@pandu.id"
    );
    assert!(parse::email("PANDU <noreply@pandu.id>").is_err());
    assert!(parse::email("noreply").is_err());
}

#[test]
fn rejections_never_echo_the_rejected_value() {
    for message in [
        parse::database_url("mysql://u:hunter2@h/db").unwrap_err(),
        parse::origin("hunter2").unwrap_err(),
        parse::email("hunter2").unwrap_err(),
        parse::flag("hunter2").unwrap_err(),
        parse::addr("hunter2").unwrap_err(),
    ] {
        assert!(!message.contains("hunter2"));
    }
}

#[test]
fn slots_are_whole_numbers_from_one_to_sixty_four() {
    assert_eq!(parse::slots("1").unwrap().get(), 1);
    assert_eq!(parse::slots("64").unwrap().get(), 64);
    for value in ["0", "65", "-3", "", "1e1", "4 "] {
        assert!(parse::slots(value).is_err(), "{value}");
    }
}

#[test]
fn email_api_url_needs_https_except_on_loopback() {
    assert!(parse::email_api_url("https://api.resend.com/emails").is_ok());
    assert!(parse::email_api_url("http://127.0.0.1:9000/emails").is_ok());
    assert!(parse::email_api_url("http://localhost:9000/emails").is_ok());
    assert!(parse::email_api_url("http://[::1]:9000/emails").is_ok());
    for public in [
        "http://api.resend.com/emails",
        "http://10.0.0.5/emails",
        "http://127.0.0.1.jahat.test/emails",
        "http://jahat.test/?@localhost",
        "http://localhost@jahat.test/emails",
        "http://jahat.test\\@localhost/emails",
    ] {
        assert!(parse::email_api_url(public).is_err(), "{public}");
    }
    assert!(parse::email_api_url("ftp://api.resend.com").is_err());
    assert!(parse::email_api_url("api.resend.com/emails").is_err());
    assert!(parse::email_api_url("https://").is_err());
}

#[test]
fn api_key_rejects_spaces_and_control_characters_and_stays_secret() {
    assert!(parse::api_key("re_abc123-XYZ").is_ok());
    for value in ["re abc", "re\tabc", "re\nabc", "re\u{7f}abc"] {
        assert!(parse::api_key(value).is_err(), "{value:?}");
    }
    assert!(!format!("{:?}", parse::api_key("re_rahasia").unwrap()).contains("rahasia"));
}

#[test]
fn connections_are_whole_numbers_from_one_to_one_hundred() {
    assert_eq!(parse::connections("1").unwrap().get(), 1);
    assert_eq!(parse::connections("100").unwrap().get(), 100);
    for value in ["0", "101", "-3", "", "1e1", "4 "] {
        assert!(parse::connections(value).is_err(), "{value}");
    }
}
