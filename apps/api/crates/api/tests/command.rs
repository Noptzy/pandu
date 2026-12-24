use pandu_api::command::Command;

#[test]
fn no_argument_means_serve() {
    assert_eq!(Command::parse(None), Ok(Command::Serve));
}

#[test]
fn health_argument_means_health_probe() {
    assert_eq!(Command::parse(Some("health")), Ok(Command::Health));
}

#[test]
fn unknown_argument_is_rejected_and_named_in_the_message() {
    let error = Command::parse(Some("migrate")).unwrap_err();

    assert!(error.to_string().contains("migrate"));
}

#[test]
fn command_names_are_case_sensitive() {
    assert!(Command::parse(Some("Health")).is_err());
}

#[test]
fn empty_argument_is_rejected() {
    assert!(Command::parse(Some("")).is_err());
}

#[test]
fn openapi_argument_means_the_openapi_export() {
    assert_eq!(Command::parse(Some("openapi")), Ok(Command::OpenApi));
}

#[test]
fn openapi_is_case_sensitive() {
    assert!(Command::parse(Some("OpenApi")).is_err());
    assert!(Command::parse(Some("OPENAPI")).is_err());
}

#[test]
fn the_error_message_lists_every_valid_command() {
    let message = Command::parse(Some("nope")).unwrap_err().to_string();

    assert!(message.contains("health") && message.contains("openapi"));
}
