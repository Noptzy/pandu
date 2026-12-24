use pandu_infrastructure::auth::valkey_scripts::{
    REFRESH_SESSION, REVOKE_SESSIONS, SLIDING_WINDOW,
};

const SCRIPTS: [&str; 3] = [REFRESH_SESSION, REVOKE_SESSIONS, SLIDING_WINDOW];

#[test]
fn every_script_reads_its_keys_from_keys_and_returns_a_number() {
    for script in SCRIPTS {
        assert!(script.contains("KEYS"), "{script}");
        assert!(script.contains("return"), "{script}");
    }
}

#[test]
fn no_script_carries_a_comment() {
    for script in SCRIPTS {
        assert!(!script.contains("--"), "{script}");
    }
}

#[test]
fn the_window_script_uses_the_server_clock_not_the_callers() {
    assert!(SLIDING_WINDOW.contains("'TIME'"));
}
