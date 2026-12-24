use pandu_infrastructure::config::mail_host::{is_loopback_host, is_loopback_url, is_private_host};

#[test]
fn loopback_is_only_this_machine() {
    for host in [
        "localhost",
        "LOCALHOST",
        "127.0.0.1",
        "127.9.9.9",
        "::1",
        "[::1]",
    ] {
        assert!(is_loopback_host(host), "{host}");
    }
    for host in ["10.0.0.1", "mailpit", "localhost.jahat.test", "0.0.0.0", ""] {
        assert!(!is_loopback_host(host), "{host}");
    }
}

#[test]
fn private_hosts_are_networks_that_never_cross_the_internet() {
    for host in [
        "127.0.0.1",
        "10.255.0.1",
        "172.31.0.1",
        "192.168.0.1",
        "169.254.1.1",
        "::ffff:10.0.0.1",
        "fd12::1",
        "fe80::1",
        "mailpit",
        "smtp.pandu.internal",
        "printer.local",
        "mail.localhost",
    ] {
        assert!(is_private_host(host), "{host}");
    }
}

#[test]
fn public_hosts_and_disguised_addresses_are_not_private() {
    for host in [
        "smtp.gmail.com",
        "8.8.8.8",
        "172.32.0.1",
        "2001:db8::1",
        "134744072",
        "0x08080808",
        "internal.jahat.com",
        "",
    ] {
        assert!(!is_private_host(host), "{host}");
    }
}

#[test]
fn a_url_is_judged_by_the_host_the_client_would_really_call() {
    assert!(is_loopback_url("http://127.0.0.1:9000/emails"));
    assert!(is_loopback_url("http://localhost/emails"));
    assert!(!is_loopback_url("http://localhost@jahat.test/"));
    assert!(!is_loopback_url("http://jahat.test/localhost"));
    assert!(!is_loopback_url("bukan url"));
}
