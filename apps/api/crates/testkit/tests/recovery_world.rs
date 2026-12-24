use pandu_application::auth::AuthError;
use pandu_domain::user::ResetToken;
use pandu_testkit::auth_world::EMAIL;
use pandu_testkit::recovery_world::{
    NEW_PASSWORD, ORIGIN, forgot, forgot_command, request_token, reset, reset_command, token_in,
    world,
};

#[test]
fn the_world_seeds_one_account_shared_by_the_auth_and_recovery_sides() {
    let (auth, recovery) = world();

    assert_eq!(auth.users.accounts().len(), 1);
    assert_eq!(recovery.users.accounts()[0].user.email().as_str(), EMAIL);
}

#[test]
fn commands_carry_the_given_text_and_a_fixed_test_ip() {
    let forgot = forgot_command("a@b.id");
    let reset = reset_command("token", "sandi");

    assert_eq!(forgot.email, "a@b.id");
    assert_eq!(reset.token, "token");
    assert_eq!(reset.password, "sandi");
    assert_eq!(forgot.client_ip, reset.client_ip);
}

#[tokio::test]
async fn requesting_a_token_returns_the_one_in_the_sent_link() {
    let (_, ports) = world();

    let token = request_token(&ports, EMAIL).await;

    let message = ports.mailer.sent().pop().unwrap();
    assert!(message.text.contains(ORIGIN));
    assert_eq!(token_in(&message), token);
    assert!(ResetToken::parse(token.expose()).is_some());
}

#[tokio::test]
async fn the_use_case_builders_wire_the_same_fakes() {
    let (_, ports) = world();

    forgot(&ports).execute(forgot_command(EMAIL)).await.unwrap();
    let token = token_in(&ports.deliver_pending().await[0]);
    let changed = reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await;
    let again = reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await;

    assert!(changed.is_ok());
    assert_eq!(again, Err(AuthError::InvalidResetToken));
}

#[test]
#[should_panic(expected = "a reset link in the email")]
fn a_message_without_a_link_is_a_test_mistake_and_says_so() {
    let (_, ports) = world();
    let message = pandu_domain::ports::EmailMessage {
        to: pandu_domain::user::Email::parse(EMAIL).unwrap(),
        subject: "tanpa tautan".to_owned(),
        text: "tidak ada apa-apa".to_owned(),
        html: String::new(),
    };
    let _ = ports;

    let _ = token_in(&message);
}
