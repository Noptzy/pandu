use pandu_application::auth::AuthError;
use pandu_domain::session::SessionToken;
use pandu_domain::user::Email;
use pandu_testkit::auth_world::{EMAIL, IP, login, login_command, rotating, world};
use pandu_testkit::{FakeTokenGenerator, SAMPLE_PASSWORD};

#[tokio::test]
async fn the_right_password_signs_in_with_a_fresh_session() {
    let ports = world();

    let signed_in = login(&ports)
        .execute(login_command(EMAIL, SAMPLE_PASSWORD))
        .await
        .unwrap();

    assert_eq!(signed_in.token, FakeTokenGenerator::token(1));
    assert_eq!(signed_in.current.email, EMAIL);
    assert_eq!(signed_in.current.business.name, "Kopi Senja");
    assert_eq!(ports.sessions.count(), 1);
}

#[tokio::test]
async fn email_case_and_surrounding_spaces_do_not_matter() {
    let ports = world();

    let signed_in = login(&ports)
        .execute(login_command("  RANI@KopiSenja.ID ", SAMPLE_PASSWORD))
        .await
        .unwrap();

    assert_eq!(signed_in.current.email, EMAIL);
}

#[tokio::test]
async fn a_wrong_password_and_an_unknown_email_give_the_same_error() {
    let ports = world();

    let wrong = login(&ports)
        .execute(login_command(EMAIL, "salah-salah-salah"))
        .await;
    let unknown = login(&ports)
        .execute(login_command("tidak@ada.id", "salah-salah-salah"))
        .await;

    assert_eq!(wrong, Err(AuthError::InvalidCredentials));
    assert_eq!(unknown, wrong);
    assert_eq!(ports.sessions.count(), 0);
}

#[tokio::test]
async fn an_unknown_email_still_pays_for_one_decoy_verification() {
    let ports = world();

    let _ = login(&ports)
        .execute(login_command("tidak@ada.id", SAMPLE_PASSWORD))
        .await;

    assert_eq!(ports.hasher.verify_calls(), 1);
    assert_eq!(ports.hasher.decoy_calls(), 1);
}

#[tokio::test]
async fn failures_are_counted_for_known_and_unknown_emails_alike() {
    let ports = world();

    for email in [EMAIL, "tidak@ada.id"] {
        let _ = login(&ports)
            .execute(login_command(email, "salah-salah-salah"))
            .await;
        let parsed = Email::parse(email).unwrap();

        assert_eq!(ports.lockout.failures(&parsed), 1, "{email}");
    }
}

#[tokio::test]
async fn a_good_login_forgets_earlier_failures() {
    let ports = world();
    let email = Email::parse(EMAIL).unwrap();
    let _ = login(&ports)
        .execute(login_command(EMAIL, "salah-salah-salah"))
        .await;

    login(&ports)
        .execute(login_command(EMAIL, SAMPLE_PASSWORD))
        .await
        .unwrap();

    assert_eq!(ports.lockout.failures(&email), 0);
}

#[tokio::test]
async fn signing_in_replaces_the_session_that_came_with_the_request() {
    let ports = world();
    let first = login(&ports)
        .execute(login_command(EMAIL, SAMPLE_PASSWORD))
        .await
        .unwrap();

    let second = login(&ports)
        .execute(rotating(EMAIL, first.token.clone()))
        .await
        .unwrap();

    assert_ne!(first.token, second.token);
    assert!(ports.sessions.get(&first.token).is_none());
    assert!(ports.sessions.get(&second.token).is_some());
}

#[tokio::test]
async fn a_stale_session_cookie_does_not_block_signing_in() {
    let ports = world();
    let stale = SessionToken::parse(&"x".repeat(43)).unwrap();

    let signed_in = login(&ports).execute(rotating(EMAIL, stale)).await;

    assert!(signed_in.is_ok());
}

#[tokio::test]
async fn the_address_and_the_normalized_email_are_both_counted() {
    let ports = world();

    let _ = login(&ports)
        .execute(login_command(" RANI@KopiSenja.ID ", SAMPLE_PASSWORD))
        .await;

    assert_eq!(ports.limiter.hits("login-ip", IP), 1);
    assert_eq!(ports.limiter.hits("login-email", EMAIL), 1);
}
