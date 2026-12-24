use chrono::TimeDelta;
use pandu_application::auth::Delivery;
use pandu_application::auth::mail::{PASSWORD_CHANGED_SUBJECT, RESET_LINK_SUBJECT};
use pandu_domain::ports::{Clock, EmailRequest};
use pandu_domain::user::Email;
use pandu_testkit::auth_world::EMAIL;
use pandu_testkit::recovery_world::{
    ORIGIN, forgot, forgot_command, request_token, token_in, world,
};
use pandu_testkit::{FakeRecoveryPorts, FakeTokenGenerator};
use uuid::Uuid;

async fn requested(email: &str) -> FakeRecoveryPorts {
    let (_, ports) = world();
    forgot(&ports).execute(forgot_command(email)).await.unwrap();
    ports
}

#[tokio::test]
async fn an_empty_outbox_is_idle() {
    let (_, ports) = world();

    assert_eq!(ports.delivery().execute().await, Ok(Delivery::Idle));
}

#[tokio::test]
async fn a_registered_email_gets_one_link_that_lives_thirty_minutes() {
    let ports = requested(EMAIL).await;

    let outcome = ports.delivery().execute().await;

    let user_id = ports.users.accounts()[0].user.id();
    let sent = ports.mailer.sent();
    assert_eq!(outcome, Ok(Delivery::Finished));
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].to.as_str(), EMAIL);
    assert_eq!(sent[0].subject, RESET_LINK_SUBJECT);
    let token = token_in(&sent[0]);
    assert_eq!(token, FakeTokenGenerator::reset(1));
    assert!(sent[0].text.contains(&format!(
        "{ORIGIN}/atur-ulang-kata-sandi#token={}",
        token.expose()
    )));
    assert!(sent[0].html.contains(token.expose()));
    assert_eq!(
        ports.resets.expires_at(&token),
        Some(ports.clock.now() + TimeDelta::minutes(30))
    );
    assert_eq!(ports.resets.pending_for(user_id), 1);
    assert_eq!(ports.outbox.requests(), []);
}

#[tokio::test]
async fn an_unknown_email_is_finished_without_a_token_or_an_email() {
    let ports = requested("tidak.ada@warung.id").await;

    let outcome = ports.delivery().execute().await;

    assert_eq!(outcome, Ok(Delivery::Finished));
    assert_eq!(ports.mailer.attempts(), 0);
    assert_eq!(ports.tokens.reset_issued(), 0);
    assert_eq!(ports.outbox.requests(), []);
}

#[tokio::test]
async fn the_link_goes_to_the_stored_address_whatever_the_spelling_asked_for() {
    let ports = requested("  RANI@KopiSenja.ID ").await;

    let sent = ports.deliver_pending().await;

    assert_eq!(sent[0].to.as_str(), EMAIL);
}

#[tokio::test]
async fn asking_again_cancels_the_earlier_link() {
    let (_, ports) = world();
    let user_id = ports.users.accounts()[0].user.id();

    let first = request_token(&ports, EMAIL).await;
    let second = request_token(&ports, EMAIL).await;

    assert_ne!(first, second);
    assert_eq!(ports.resets.rows_for(user_id), 2);
    assert_eq!(ports.resets.pending_for(user_id), 1);
    assert!(ports.resets.used_at(&first).is_some());
    assert!(ports.resets.used_at(&second).is_none());
}

#[tokio::test]
async fn a_changed_password_is_announced_with_a_link_to_ask_again() {
    let (_, ports) = world();
    let user_id = ports.users.accounts()[0].user.id();
    let request = EmailRequest::PasswordChanged { user_id };
    ports
        .outbox
        .push(Uuid::now_v7(), request, ports.clock.now());

    let sent = ports.deliver_pending().await;

    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].subject, PASSWORD_CHANGED_SUBJECT);
    assert_eq!(sent[0].to.as_str(), EMAIL);
    assert!(sent[0].text.contains(&format!("{ORIGIN}/lupa-kata-sandi")));
}

#[tokio::test]
async fn a_notice_for_a_deleted_account_is_finished_quietly() {
    let (_, ports) = world();
    let request = EmailRequest::PasswordChanged {
        user_id: Uuid::now_v7(),
    };
    ports
        .outbox
        .push(Uuid::now_v7(), request, ports.clock.now());

    assert_eq!(ports.delivery().execute().await, Ok(Delivery::Finished));
    assert_eq!(ports.mailer.attempts(), 0);
    assert_eq!(ports.outbox.requests(), []);
}

#[tokio::test]
async fn requests_are_delivered_in_the_order_they_became_due() {
    let (_, ports) = world();
    let user_id = ports.users.accounts()[0].user.id();
    let now = ports.clock.now();
    let link = EmailRequest::ResetLink {
        email: Email::parse(EMAIL).unwrap(),
    };
    ports.outbox.push(
        Uuid::now_v7(),
        EmailRequest::PasswordChanged { user_id },
        now,
    );
    ports
        .outbox
        .push(Uuid::now_v7(), link, now - TimeDelta::seconds(1));

    let sent = ports.deliver_pending().await;

    let subjects: Vec<&str> = sent
        .iter()
        .map(|message| message.subject.as_str())
        .collect();
    assert_eq!(subjects, [RESET_LINK_SUBJECT, PASSWORD_CHANGED_SUBJECT]);
}
