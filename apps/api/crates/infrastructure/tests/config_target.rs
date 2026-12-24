use pandu_infrastructure::config::target::connection_target;

#[test]
fn credentials_are_dropped_and_host_and_port_stay() {
    assert_eq!(
        connection_target("postgres://pandu:rahasia@db.internal:5432/pandu"),
        "db.internal:5432"
    );
    assert_eq!(
        connection_target("redis://:rahasia@127.0.0.1:6390"),
        "127.0.0.1:6390"
    );
}

#[test]
fn a_url_without_credentials_keeps_its_authority() {
    assert_eq!(connection_target("redis://cache:6379"), "cache:6379");
    assert_eq!(
        connection_target("postgres://db:5432/pandu?sslmode=disable"),
        "db:5432"
    );
}

#[test]
fn a_password_with_slashes_and_at_signs_never_leaks() {
    for url in [
        "postgres://pandu:p/ss@word@host:5432/pandu",
        "postgres://pandu:p?ss/word@host:5432/pandu",
        "postgres://pandu:a@b@host:5432/pandu",
    ] {
        let target = connection_target(url);
        assert_eq!(target, "host:5432", "{url}");
        assert!(!target.contains("ss") && !target.contains("pandu"));
    }
}

#[test]
fn an_ipv6_literal_is_kept_whole() {
    assert_eq!(
        connection_target("postgres://u:p@[::1]:5432/pandu"),
        "[::1]:5432"
    );
}

#[test]
fn unreadable_input_gives_a_neutral_label() {
    for url in ["", "postgres://", "postgres://user:pw@", "://", "@/"] {
        assert_eq!(connection_target(url), "alamat tidak diketahui", "{url:?}");
    }
}

#[test]
fn a_bare_host_without_a_scheme_is_still_cut_at_the_path() {
    assert_eq!(connection_target("host:5432/pandu"), "host:5432");
}

#[test]
fn an_at_sign_in_the_query_never_changes_the_host() {
    for (url, expected) in [
        ("postgres://db:5432/pandu?password=a@b", "db:5432"),
        ("postgres://db:5432?password=a@b", "db:5432"),
        ("postgres://u:p@db:5432/pandu?options=x@y@z", "db:5432"),
        ("redis://cache:6379?auth=s@cret#frag@ment", "cache:6379"),
    ] {
        assert_eq!(connection_target(url), expected, "{url}");
    }
}

#[test]
fn an_unencoded_slash_in_a_password_never_leaks_its_digits() {
    for url in [
        "postgres://user:12/x@host/db",
        "postgres://user:12?x@host/db",
        "postgres://user:12#x@host/db",
        "redis://default:6379/abc@cache:6379",
        "postgres://pandu:a@b/c@host:5432/pandu",
    ] {
        let target = connection_target(url);
        assert_eq!(target, "alamat tidak diketahui", "{url}");
    }
}

#[test]
fn an_at_sign_in_the_path_is_ambiguous_so_nothing_is_guessed() {
    for url in [
        "postgres://db:5432/pa@ndu",
        "postgres://u:p@db:5432/a@b/c@d",
    ] {
        assert_eq!(connection_target(url), "alamat tidak diketahui", "{url}");
    }
}

#[test]
fn a_url_without_userinfo_keeps_the_whole_authority() {
    assert_eq!(
        connection_target("postgres://db.internal/pandu"),
        "db.internal"
    );
    assert_eq!(
        connection_target("postgres://[::1]:5432/pandu"),
        "[::1]:5432"
    );
}

#[test]
fn an_encoded_at_sign_in_the_userinfo_is_dropped_with_the_rest() {
    let target = connection_target("postgres://us%40er:pa%40ss@db:5432/pandu");

    assert_eq!(target, "db:5432");
}
