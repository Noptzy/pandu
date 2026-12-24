use pandu_infrastructure::config::Secret;

#[test]
fn expose_returns_the_original_value() {
    assert_eq!(Secret::new("hunter2").expose(), "hunter2");
}

#[test]
fn debug_output_never_contains_the_value() {
    let printed = format!("{:?}", Secret::new("hunter2"));

    assert!(!printed.contains("hunter2"));
    assert!(printed.contains("redacted"));
}

#[test]
fn debug_output_is_redacted_inside_containers() {
    let printed = format!("{:?}", Some(Secret::new("hunter2")));

    assert!(!printed.contains("hunter2"));
}

#[test]
fn empty_secret_is_redacted_too() {
    assert_eq!(format!("{:?}", Secret::new("")), "Secret(<redacted>)");
}

#[test]
fn clones_compare_equal_and_different_values_do_not() {
    let secret = Secret::new("a");

    assert_eq!(secret.clone(), secret);
    assert_ne!(Secret::new("b"), secret);
}
