use std::time::Duration;

use pandu_application::auth::{AuthError, Conflict};
use pandu_testkit::auth_world::{register, register_command, world};
use pandu_testkit::{FakePasswordHasher, FakeTokenGenerator};

#[tokio::test]
async fn creates_the_user_and_the_first_business_then_signs_in() {
    let ports = world();

    let signed_in = register(&ports)
        .execute(register_command("budi@warung.id"))
        .await
        .unwrap();

    assert_eq!(ports.users.accounts().len(), 2);
    assert_eq!(signed_in.current.first_name, "Budi");
    assert_eq!(signed_in.current.email, "budi@warung.id");
    assert_eq!(signed_in.current.business.name, "Warung Budi");
    assert!(!signed_in.current.onboarded());
    assert_eq!(signed_in.token, FakeTokenGenerator::token(1));
    let (session, time_to_live) = ports.sessions.get(&signed_in.token).unwrap();
    assert_eq!(session.user_id, signed_in.current.id);
    assert_eq!(session.business_id, signed_in.current.business.id);
    assert_eq!(time_to_live, Duration::from_mins(30));
}

#[tokio::test]
async fn the_business_belongs_to_the_new_user() {
    let ports = world();

    register(&ports)
        .execute(register_command("budi@warung.id"))
        .await
        .unwrap();

    let created = &ports.users.accounts()[1];
    assert_eq!(created.business.owner_id(), created.user.id());
}

#[tokio::test]
async fn stores_only_the_hash_and_keeps_the_password_exactly_as_typed() {
    let ports = world();
    let mut command = register_command("budi@warung.id");
    command.password = "  sandi 🍜 dengan spasi  ".to_owned();

    register(&ports).execute(command).await.unwrap();

    let stored = &ports.users.accounts()[1];
    assert_eq!(
        stored.user.password_hash(),
        &FakePasswordHasher::hash_of("  sandi 🍜 dengan spasi  ")
    );
    assert_eq!(ports.hasher.hash_calls(), 1);
}

#[tokio::test]
async fn an_email_that_differs_only_by_case_or_spaces_is_a_conflict() {
    let ports = world();

    for email in [
        "RANI@KOPISENJA.ID",
        "  rani@kopisenja.id  ",
        "Rani@KopiSenja.id",
    ] {
        let error = register(&ports)
            .execute(register_command(email))
            .await
            .unwrap_err();

        assert_eq!(error, AuthError::Conflict(Conflict::EmailTaken), "{email}");
    }
    assert_eq!(ports.users.accounts().len(), 1);
    assert_eq!(ports.sessions.count(), 0);
}

#[tokio::test]
async fn the_stored_email_keeps_its_shape_but_matches_ignoring_case() {
    let ports = world();

    register(&ports)
        .execute(register_command("  Budi@Warung.ID "))
        .await
        .unwrap();

    let again = register(&ports)
        .execute(register_command("budi@warung.id"))
        .await;
    assert_eq!(
        ports.users.accounts()[1].user.email().as_str(),
        "Budi@Warung.ID"
    );
    assert_eq!(again, Err(AuthError::Conflict(Conflict::EmailTaken)));
}
