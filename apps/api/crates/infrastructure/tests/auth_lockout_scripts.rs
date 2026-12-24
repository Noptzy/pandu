use pandu_infrastructure::auth::lockout_scripts::{
    CLEAR_ACCOUNT, COUNT_FAILURE, EXTEND_LOCK, FORGIVE_CLIENT,
};

const SCRIPTS: [&str; 4] = [COUNT_FAILURE, EXTEND_LOCK, FORGIVE_CLIENT, CLEAR_ACCOUNT];

#[test]
fn every_script_reads_its_key_from_keys_and_returns_something() {
    for script in SCRIPTS {
        assert!(script.contains("KEYS[1]"), "{script}");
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
fn counting_stops_while_locked_and_never_extends_an_existing_window() {
    assert!(COUNT_FAILURE.contains("'EXISTS'"));
    assert!(COUNT_FAILURE.contains("if own == 1 then"));
    assert!(COUNT_FAILURE.contains("if total == 1 then"));
}
