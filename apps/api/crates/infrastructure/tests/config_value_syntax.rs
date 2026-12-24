use pandu_infrastructure::config::value_syntax::{is_email, is_host_and_port, is_origin, is_url};

const POSTGRES: [&str; 2] = ["postgres", "postgresql"];

#[test]
fn urls_with_credentials_host_port_and_path_are_accepted() {
    for value in [
        "postgres://pandu:secret@127.0.0.1:5432/pandu",
        "postgresql://db.internal/pandu?sslmode=disable",
        "postgres://user@localhost",
        "postgres://pandu_db:5432",
        "postgres://[::1]:5432/pandu",
        "postgres://[::1]/pandu",
    ] {
        assert!(is_url(value, &POSTGRES), "{value}");
    }
}

#[test]
fn passwords_may_be_empty_or_contain_an_at_sign() {
    assert!(is_url("redis://:@127.0.0.1:6379", &["redis"]));
    assert!(is_url("redis://:p@ss@127.0.0.1:6379", &["redis"]));
}

#[test]
fn urls_with_the_wrong_or_no_scheme_are_rejected() {
    for value in [
        "mysql://host/db",
        "POSTGRES://host/db",
        "host/db",
        "://host",
        "",
    ] {
        assert!(!is_url(value, &POSTGRES), "{value}");
    }
}

#[test]
fn urls_without_a_host_are_rejected() {
    for value in [
        "postgres://",
        "postgres:///db",
        "postgres://user:pw@/db",
        "postgres://:5432",
    ] {
        assert!(!is_url(value, &POSTGRES), "{value}");
    }
}

#[test]
fn urls_with_bad_ports_are_rejected() {
    for value in [
        "postgres://host:0",
        "postgres://host:65536",
        "postgres://host:+80",
        "postgres://host:",
        "postgres://host:abc",
        "postgres://[::1]5432",
        "postgres://[::1]:x",
    ] {
        assert!(!is_url(value, &POSTGRES), "{value}");
    }
}

#[test]
fn urls_with_whitespace_or_control_characters_are_rejected() {
    for value in [
        "postgres://host/my db",
        "postgres://host\n",
        "postgres://ho st",
        "postgres://host/\t",
    ] {
        assert!(!is_url(value, &POSTGRES), "{value:?}");
    }
}

#[test]
fn bracketed_hosts_must_be_ipv6_addresses() {
    for value in [
        "postgres://[host]:5432",
        "postgres://[::1",
        "postgres://[]:5432",
    ] {
        assert!(!is_url(value, &POSTGRES), "{value}");
    }
}

#[test]
fn urls_with_an_unescaped_slash_in_the_password_are_rejected() {
    assert!(!is_url("postgres://user:pa/ss@host/db", &POSTGRES));
}

#[test]
fn an_empty_scheme_list_accepts_nothing() {
    assert!(!is_url("postgres://host/db", &[]));
}

#[test]
fn origins_are_scheme_host_and_optional_port() {
    for value in [
        "http://localhost:5180",
        "https://pandu.id",
        "https://app.pandu.id:8443",
        "http://127.0.0.1:3000",
        "http://[::1]:5180",
    ] {
        assert!(is_origin(value), "{value}");
    }
}

#[test]
fn origins_with_paths_credentials_or_other_schemes_are_rejected() {
    for value in [
        "http://localhost:5180/",
        "https://pandu.id/app",
        "https://user@pandu.id",
        "https://pandu.id?x=1",
        "ftp://pandu.id",
        "localhost:5180",
        "pandu.id",
        "http://",
        "https://",
        "",
    ] {
        assert!(!is_origin(value), "{value}");
    }
}

#[test]
fn plain_email_addresses_are_accepted() {
    for value in [
        "noreply@pandu.id",
        "no.reply+ops@mail.pandu.id",
        "a@localhost",
    ] {
        assert!(is_email(value), "{value}");
    }
}

#[test]
fn malformed_email_addresses_are_rejected() {
    for value in [
        "",
        "noreply",
        "@pandu.id",
        "noreply@",
        "noreply@@pandu.id",
        "no reply@pandu.id",
        "noreply@pandu .id",
        "noreply@.pandu.id",
        "noreply@pandu..id",
        "PANDU <noreply@pandu.id>",
        "a,b@pandu.id",
    ] {
        assert!(!is_email(value), "{value}");
    }
}

#[test]
fn host_and_port_accepts_hosts_with_or_without_a_port_and_bracketed_ipv6() {
    for value in [
        "db",
        "db:5432",
        "db.internal:1",
        "127.0.0.1:65535",
        "[::1]",
        "[::1]:5432",
    ] {
        assert!(is_host_and_port(value), "{value}");
    }
}

#[test]
fn host_and_port_rejects_empty_hosts_bad_ports_and_credentials() {
    for value in [
        "", ":5432", "db:", "db:0", "db:65536", "db:p", "u:p@db", "db/pandu", "[::1", "[nope]:1",
    ] {
        assert!(!is_host_and_port(value), "{value}");
    }
}
