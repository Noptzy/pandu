use pandu_application::auth::{AuthError, InvalidInput};
use pandu_domain::user::{Email, EmailError, PasswordError};
use pandu_testkit::SAMPLE_PASSWORD;
use pandu_testkit::auth_world::{EMAIL, login, login_command, world};

#[tokio::test]
async fn a_password_shorter_than_the_policy_can_never_match_and_counts_as_a_failure() {
    let ports = world();

    let result = login(&ports)
        .execute(login_command(EMAIL, &"a".repeat(11)))
        .await;

    assert_eq!(result, Err(AuthError::InvalidCredentials));
    assert_eq!(ports.hasher.verify_calls(), 0);
    assert_eq!(ports.lockout.failures(&Email::parse(EMAIL).unwrap()), 1);
}

#[tokio::test]
async fn blank_and_oversized_passwords_are_invalid_input_and_cost_nothing() {
    for (password, expected) in [
        (String::new(), PasswordError::Blank),
        ("   ".to_owned(), PasswordError::Blank),
        ("a".repeat(129), PasswordError::TooLong),
        ("a".repeat(100_000), PasswordError::TooLong),
    ] {
        let ports = world();

        let result = login(&ports).execute(login_command(EMAIL, &password)).await;

        assert_eq!(
            result,
            Err(AuthError::InvalidInput(vec![InvalidInput::Password(
                expected
            )]))
        );
        assert_eq!(
            ports
                .limiter
                .hits("login-ip", pandu_testkit::auth_world::IP),
            0
        );
        assert_eq!(ports.hasher.verify_calls(), 0);
    }
}

#[tokio::test]
async fn a_malformed_email_is_invalid_input_not_a_credential_failure() {
    for email in ["", "   ", "bukan-email", "a@b", "@kopi.id", "🍜@🍜.id"] {
        let ports = world();

        let result = login(&ports)
            .execute(login_command(email, SAMPLE_PASSWORD))
            .await;

        assert!(
            matches!(result, Err(AuthError::InvalidInput(ref issues))
                if matches!(issues[0], InvalidInput::Email(_))),
            "{email:?}"
        );
        assert_eq!(ports.hasher.verify_calls(), 0);
    }
}

#[tokio::test]
async fn both_a_bad_email_and_a_blank_password_are_reported() {
    let ports = world();

    let result = login(&ports).execute(login_command("", "")).await;

    assert_eq!(
        result,
        Err(AuthError::InvalidInput(vec![
            InvalidInput::Email(EmailError::Empty),
            InvalidInput::Password(PasswordError::Blank),
        ]))
    );
}

#[tokio::test]
async fn unicode_and_emoji_passwords_are_compared_exactly() {
    let ports = world();
    let mut register = pandu_testkit::auth_world::register_command("budi@warung.id");
    register.password = "kata sandi 🍜 Ñandú".to_owned();
    pandu_testkit::auth_world::register(&ports)
        .execute(register)
        .await
        .unwrap();

    let right = login(&ports)
        .execute(login_command("budi@warung.id", "kata sandi 🍜 Ñandú"))
        .await;
    let wrong = login(&ports)
        .execute(login_command("budi@warung.id", "kata sandi 🍜 Nandu"))
        .await;

    assert!(right.is_ok());
    assert_eq!(wrong, Err(AuthError::InvalidCredentials));
}
