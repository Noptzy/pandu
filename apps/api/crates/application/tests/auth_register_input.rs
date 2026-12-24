use pandu_application::auth::{AuthError, InvalidInput};
use pandu_domain::user::PasswordError;
use pandu_testkit::auth_world::{register, register_command, world};

#[tokio::test]
async fn passwords_of_eleven_and_one_hundred_twenty_nine_characters_are_refused() {
    for (password, expected) in [
        ("a".repeat(11), PasswordError::TooShort),
        ("a".repeat(129), PasswordError::TooLong),
        (" ".repeat(12), PasswordError::Blank),
        (String::new(), PasswordError::Blank),
    ] {
        let ports = world();
        let mut command = register_command("budi@warung.id");
        command.password = password;

        let error = register(&ports).execute(command).await.unwrap_err();

        assert_eq!(
            error,
            AuthError::InvalidInput(vec![InvalidInput::Password(expected)])
        );
        assert_eq!(ports.hasher.hash_calls(), 0);
        assert_eq!(ports.users.accounts().len(), 1);
    }
}

#[tokio::test]
async fn passwords_of_twelve_and_one_hundred_twenty_eight_characters_pass() {
    for length in [12, 128] {
        let ports = world();
        let mut command = register_command("budi@warung.id");
        command.password = "k".repeat(length);

        assert!(register(&ports).execute(command).await.is_ok(), "{length}");
    }
}

#[tokio::test]
async fn emoji_count_as_one_character_each_in_the_password() {
    let ports = world();
    let mut command = register_command("budi@warung.id");
    command.password = "🍜".repeat(12);

    assert!(register(&ports).execute(command).await.is_ok());
}

#[tokio::test]
async fn every_invalid_field_is_reported_together() {
    let ports = world();
    let mut command = register_command("bukan-email");
    command.name = "A".to_owned();
    command.password = "pendek".to_owned();
    command.business_name = "K".to_owned();

    let error = register(&ports).execute(command).await.unwrap_err();

    let AuthError::InvalidInput(issues) = error else {
        panic!("expected invalid input");
    };
    assert_eq!(issues.len(), 4);
    assert!(matches!(issues[0], InvalidInput::Name(_)));
    assert!(matches!(issues[1], InvalidInput::Email(_)));
    assert!(matches!(issues[2], InvalidInput::Password(_)));
    assert!(matches!(issues[3], InvalidInput::BusinessName(_)));
}

#[tokio::test]
async fn a_one_letter_or_emoji_only_business_name_is_refused() {
    for name in ["K", "🍜🍜", "  1  ", ""] {
        let ports = world();
        let mut command = register_command("budi@warung.id");
        command.business_name = name.to_owned();

        let error = register(&ports).execute(command).await.unwrap_err();

        assert!(matches!(error, AuthError::InvalidInput(_)), "{name:?}");
        assert_eq!(ports.users.accounts().len(), 1);
    }
}

#[tokio::test]
async fn unicode_names_and_business_names_are_accepted() {
    let ports = world();
    let mut command = register_command("budi@warung.id");
    command.name = "Nyoman Ñandú".to_owned();
    command.business_name = "Kedai Kopi ☕ Éclair".to_owned();

    let signed_in = register(&ports).execute(command).await.unwrap();

    assert_eq!(signed_in.current.first_name, "Nyoman");
    assert_eq!(signed_in.current.business.name, "Kedai Kopi ☕ Éclair");
}
