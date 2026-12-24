use pandu_infrastructure::cache::import_scripts::{PUT_PREVIEW, RESTORE_PREVIEW, TAKE_PREVIEW};

#[test]
fn every_script_works_on_the_one_key_it_is_given() {
    for script in [PUT_PREVIEW, TAKE_PREVIEW, RESTORE_PREVIEW] {
        assert!(script.contains("KEYS[1]"), "{script}");
        assert!(!script.contains("KEYS[2]"), "{script}");
        assert!(!script.contains("--"), "{script}");
    }
}

#[test]
fn writing_scripts_always_set_an_expiry() {
    for script in [PUT_PREVIEW, RESTORE_PREVIEW] {
        assert!(script.contains("'PEXPIRE'"), "{script}");
    }
}
