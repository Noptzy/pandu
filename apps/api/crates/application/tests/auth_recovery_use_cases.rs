use pandu_application::auth::{
    AuthError, ForgotPasswordCommand, RecoveryCatalog, RecoveryUseCases, ResetPasswordCommand,
};
use pandu_testkit::recovery_world::{NEW_PASSWORD, token_in, world};
use pandu_testkit::{FakeRecoveryPorts, FakeTokenGenerator};

fn catalog() -> (impl RecoveryCatalog, FakeRecoveryPorts) {
    let (_, ports) = world();
    (RecoveryUseCases::new(ports.use_case_ports()), ports)
}

fn forgot(email: &str) -> ForgotPasswordCommand {
    ForgotPasswordCommand {
        email: email.to_owned(),
        client_ip: "203.0.113.7".to_owned(),
    }
}

fn reset(token: &str, password: &str) -> ResetPasswordCommand {
    ResetPasswordCommand {
        token: token.to_owned(),
        password: password.to_owned(),
        client_ip: "203.0.113.7".to_owned(),
    }
}

#[tokio::test]
async fn forgot_queues_a_link_that_is_delivered_later() {
    let (catalog, ports) = catalog();
    let dynamic: &dyn RecoveryCatalog = &catalog;

    dynamic
        .forgot_password(forgot("rani@kopisenja.id"))
        .await
        .unwrap();

    let sent = ports.deliver_pending().await;
    assert_eq!(sent.len(), 1);
}

#[tokio::test]
async fn forgot_for_an_unknown_email_succeeds_the_same_way_and_sends_nothing() {
    let (catalog, ports) = catalog();

    let outcome = catalog.forgot_password(forgot("tidak.ada@warung.id")).await;
    ports.deliver_pending().await;

    assert_eq!(outcome, Ok(()));
    assert_eq!(ports.mailer.attempts(), 0);
}

#[tokio::test]
async fn forgot_reports_validation_and_rate_limit_errors_before_queueing_anything() {
    let (catalog, ports) = catalog();

    let invalid = catalog.forgot_password(forgot("bukan-email")).await;
    ports
        .limiter
        .force_block("forgot-ip", std::time::Duration::from_mins(5));
    let limited = catalog.forgot_password(forgot("rani@kopisenja.id")).await;
    ports.deliver_pending().await;

    assert!(matches!(invalid, Err(AuthError::InvalidInput(_))));
    assert!(matches!(limited, Err(AuthError::RateLimited { .. })));
    assert_eq!(ports.mailer.attempts(), 0);
}

#[tokio::test]
async fn reset_changes_the_password_and_queues_the_notice() {
    let (catalog, ports) = catalog();
    catalog
        .forgot_password(forgot("rani@kopisenja.id"))
        .await
        .unwrap();
    let token = token_in(&ports.deliver_pending().await[0]);

    catalog
        .reset_password(reset(token.expose(), NEW_PASSWORD))
        .await
        .unwrap();

    let sent = ports.deliver_pending().await;
    assert_eq!(sent[1].subject, "Kata sandi PANDU-mu sudah diubah");
    assert_eq!(
        *ports.users.accounts()[0].user.password_hash(),
        pandu_testkit::FakePasswordHasher::hash_of(NEW_PASSWORD)
    );
}

#[tokio::test]
async fn reset_with_a_bad_token_fails_and_sends_no_notice() {
    let (catalog, ports) = catalog();

    let outcome = catalog
        .reset_password(reset(FakeTokenGenerator::reset(9).expose(), NEW_PASSWORD))
        .await;
    ports.deliver_pending().await;

    assert_eq!(outcome, Err(AuthError::InvalidResetToken));
    assert_eq!(ports.mailer.attempts(), 0);
}
