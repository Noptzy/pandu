use pandu_infrastructure::observability::logger;

#[test]
fn valid_directives_are_kept() {
    assert_eq!(logger::filter("debug").to_string(), "debug");
}

#[test]
fn per_target_directives_are_kept() {
    let printed = logger::filter("warn,pandu_api=trace").to_string();

    assert!(printed.contains("pandu_api=trace"));
    assert!(printed.contains("warn"));
}

#[test]
fn unparsable_directives_fall_back_to_info() {
    assert_eq!(logger::filter("info[").to_string(), "info");
}

#[test]
fn empty_directives_do_not_panic() {
    let _ = logger::filter("");
}

#[test]
fn init_installs_a_subscriber_that_accepts_events() {
    logger::init("info");

    tracing::info!(request_id = "logger-test", "event after init");
    tracing::debug!("filtered out by default");
}
