use pandu_application::auth::mail::PASSWORD_CHANGED_SUBJECT;
use pandu_domain::ports::{LockScope, LoginLockout};
use pandu_domain::session::Session;
use pandu_domain::user::Email;
use pandu_testkit::auth_world::{EMAIL, IP};
use pandu_testkit::recovery_world::{NEW_PASSWORD, request_token, reset, reset_command, world};
use pandu_testkit::{FakePasswordHasher, FakeRecoveryPorts, FakeTokenGenerator};

fn stored_hash(ports: &FakeRecoveryPorts, index: usize) -> pandu_domain::user::PasswordHash {
    ports.users.accounts()[index].user.password_hash().clone()
}

fn sign_in(ports: &FakeRecoveryPorts, index: usize, number: usize) {
    let account = &ports.users.accounts()[index];
    let session = Session::start(
        account.user.id(),
        account.business.id(),
        pandu_domain::ports::Clock::now(&ports.clock),
    );
    ports.sessions.seed(
        &FakeTokenGenerator::token(number),
        session,
        std::time::Duration::from_mins(30),
    );
}

#[tokio::test]
async fn a_valid_token_saves_the_new_password_hash_and_marks_the_token_used() {
    let (_, ports) = world();
    let token = request_token(&ports, EMAIL).await;

    reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await
        .unwrap();

    assert_eq!(
        stored_hash(&ports, 0),
        FakePasswordHasher::hash_of(NEW_PASSWORD)
    );
    assert!(ports.resets.used_at(&token).is_some());
    assert_eq!(ports.hasher.hash_calls(), 1);
}

#[tokio::test]
async fn every_session_of_the_user_dies_and_other_users_keep_theirs() {
    let (auth, ports) = world();
    let _ = auth
        .users
        .clone()
        .with_account(pandu_testkit::sample_account(
            "budi@warung.id",
            "Warung Budi",
        ));
    sign_in(&ports, 0, 1);
    sign_in(&ports, 0, 2);
    sign_in(&ports, 0, 3);
    sign_in(&ports, 1, 4);
    let token = request_token(&ports, EMAIL).await;

    reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await
        .unwrap();

    assert_eq!(ports.sessions.count(), 1);
    for number in 1..=3 {
        assert!(
            ports
                .sessions
                .get(&FakeTokenGenerator::token(number))
                .is_none()
        );
    }
    assert!(ports.sessions.get(&FakeTokenGenerator::token(4)).is_some());
}

#[tokio::test]
async fn the_account_lock_and_the_failure_count_are_cleared() {
    let (_, ports) = world();
    let email = Email::parse(EMAIL).unwrap();
    for _ in 0..5 {
        ports
            .lockout
            .record_failure(&email, IP, std::time::Duration::from_hours(1))
            .await
            .unwrap();
    }
    ports
        .lockout
        .lock(
            &email,
            LockScope::Account,
            std::time::Duration::from_mins(15),
        )
        .await
        .unwrap();
    let token = request_token(&ports, EMAIL).await;

    reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await
        .unwrap();

    assert_eq!(ports.lockout.locked_for(&email), None);
    assert_eq!(ports.lockout.failures(&email), 0);
    assert_eq!(ports.lockout.account_failures(&email), 0);
}

#[tokio::test]
async fn the_change_is_announced_by_email_without_any_secret() {
    let (_, ports) = world();
    let token = request_token(&ports, EMAIL).await;

    reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await
        .unwrap();
    let sent = ports.deliver_pending().await;

    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].subject, PASSWORD_CHANGED_SUBJECT);
    assert!(!sent[1].text.contains(token.expose()));
    assert!(!sent[1].html.contains(NEW_PASSWORD));
}
