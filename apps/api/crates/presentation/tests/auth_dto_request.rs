use pandu_presentation::auth::dto::{LoginRequest, RegisterRequest};
use serde_json::json;

#[test]
fn registration_reads_camel_case_fields() {
    let request: RegisterRequest = serde_json::from_value(json!({
        "name": "Rani",
        "email": "rani@kopi.id",
        "password": "kata-sandi-panjang",
        "businessName": "Kopi Senja"
    }))
    .unwrap();

    assert_eq!(request.name, "Rani");
    assert_eq!(request.business_name, "Kopi Senja");
}

#[test]
fn missing_fields_become_empty_text_so_validation_can_name_each_one() {
    let register: RegisterRequest = serde_json::from_value(json!({})).unwrap();
    let login: LoginRequest = serde_json::from_value(json!({})).unwrap();

    assert_eq!(register.name, "");
    assert_eq!(register.email, "");
    assert_eq!(register.password, "");
    assert_eq!(register.business_name, "");
    assert_eq!((login.email.as_str(), login.password.as_str()), ("", ""));
}

#[test]
fn snake_case_names_and_wrong_types_are_not_accepted() {
    let snake: RegisterRequest = serde_json::from_value(json!({"business_name": "Kopi"})).unwrap();

    assert_eq!(snake.business_name, "");
    for value in [
        json!({"name": 5}),
        json!({"email": null}),
        json!({"password": ["a"]}),
        json!("teks"),
    ] {
        assert!(
            serde_json::from_value::<RegisterRequest>(value.clone()).is_err(),
            "{value}"
        );
    }
    for value in [
        json!({"email": 5}),
        json!({"password": null}),
        json!({"password": ["a"]}),
        json!("teks"),
    ] {
        assert!(
            serde_json::from_value::<LoginRequest>(value.clone()).is_err(),
            "{value}"
        );
    }
}

#[test]
fn unknown_extra_fields_are_ignored_and_values_are_kept_untrimmed() {
    let request: LoginRequest = serde_json::from_value(json!({
        "email": "  rani@kopi.id ",
        "password": "  spasi  ",
        "peran": "admin"
    }))
    .unwrap();

    assert_eq!(request.email, "  rani@kopi.id ");
    assert_eq!(request.password, "  spasi  ");
}

#[test]
fn forgot_and_reset_requests_read_their_fields_and_default_to_empty_text() {
    use pandu_presentation::auth::dto::{ForgotPasswordRequest, ResetPasswordRequest};

    let forgot: ForgotPasswordRequest =
        serde_json::from_value(json!({"email": "rani@kopi.id"})).unwrap();
    let reset: ResetPasswordRequest =
        serde_json::from_value(json!({"token": "abc", "password": "kata-sandi-panjang"})).unwrap();
    let empty_forgot: ForgotPasswordRequest = serde_json::from_value(json!({})).unwrap();
    let empty_reset: ResetPasswordRequest = serde_json::from_value(json!({})).unwrap();

    assert_eq!(forgot.email, "rani@kopi.id");
    assert_eq!(
        (reset.token.as_str(), reset.password.as_str()),
        ("abc", "kata-sandi-panjang")
    );
    assert_eq!(empty_forgot.email, "");
    assert_eq!(
        (empty_reset.token.as_str(), empty_reset.password.as_str()),
        ("", "")
    );
}

#[test]
fn wrong_types_in_recovery_requests_are_rejected() {
    use pandu_presentation::auth::dto::{ForgotPasswordRequest, ResetPasswordRequest};

    assert!(serde_json::from_value::<ForgotPasswordRequest>(json!({"email": 1})).is_err());
    assert!(serde_json::from_value::<ResetPasswordRequest>(json!({"token": null})).is_err());
}
