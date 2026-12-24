use pandu_application::auth::{LogoutUseCase, ResetPasswordCommand};
use pandu_testkit::auth_world::{
    EMAIL, IP, login, login_command, register, register_command, world,
};
use pandu_testkit::business_world::{delete_business, delete_command, owner_of};
use pandu_testkit::recovery_world::{NEW_PASSWORD, request_token, reset, reset_command};
use pandu_testkit::{CapturedLogs, SAMPLE_PASSWORD, capture_logs, fake_recovery_ports};

const WRONG: &str = "salah-salah-salah";

fn assert_events(logs: &CapturedLogs, events: &[&str]) {
    let text = logs.text();
    for event in events {
        assert!(
            text.contains(&format!("security_event=\"{event}\"")),
            "{event} missing in {text}"
        );
    }
}

fn assert_no_secrets(logs: &CapturedLogs) {
    let text = logs.text().to_lowercase();
    for secret in [
        EMAIL,
        "budi@warung.id",
        WRONG,
        SAMPLE_PASSWORD,
        NEW_PASSWORD,
    ] {
        assert!(!text.contains(secret), "{secret} leaked");
    }
}

#[tokio::test]
async fn failures_locks_and_refusals_are_logged_without_secrets() {
    let (logs, _guard) = capture_logs();
    let ports = world();

    for _ in 0..6 {
        let _ = login(&ports).execute(login_command(EMAIL, WRONG)).await;
    }

    assert_events(
        &logs,
        &["login_failed", "login_locked", "login_refused_while_locked"],
    );
    assert!(logs.text().contains(IP));
    assert_no_secrets(&logs);
}

#[tokio::test]
async fn rate_limits_are_logged_with_their_bucket() {
    let (logs, _guard) = capture_logs();
    let ports = world();
    ports
        .limiter
        .force_block("login-ip", std::time::Duration::from_mins(1));

    let _ = login(&ports)
        .execute(login_command(EMAIL, SAMPLE_PASSWORD))
        .await;

    assert_events(&logs, &["rate_limited"]);
    assert!(logs.text().contains("login-ip"));
}

#[tokio::test]
async fn joining_and_leaving_are_logged() {
    let (logs, _guard) = capture_logs();
    let ports = world();

    let signed_in = register(&ports)
        .execute(register_command("budi@warung.id"))
        .await
        .unwrap();
    LogoutUseCase::new(ports.sessions.clone())
        .execute(Some(&signed_in.token))
        .await
        .unwrap();

    assert_events(&logs, &["registered", "logged_out"]);
    assert!(!logs.text().contains(signed_in.token.expose()));
    assert_no_secrets(&logs);
}

#[tokio::test]
async fn a_successful_reset_is_logged_and_a_rejected_one_is_silent_about_the_token() {
    let (logs, _guard) = capture_logs();
    let ports = fake_recovery_ports(&world());
    let token = request_token(&ports, EMAIL).await;
    let command: ResetPasswordCommand = reset_command(token.expose(), NEW_PASSWORD);

    reset(&ports).execute(command).await.unwrap();
    let _ = reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await;

    assert_events(&logs, &["password_reset"]);
    assert!(!logs.text().contains(token.expose()));
    assert_no_secrets(&logs);
}

#[tokio::test]
async fn deleting_the_account_leaves_an_audit_line_with_ids_only() {
    let (logs, _guard) = capture_logs();
    let ports = world();
    let account = ports.users.accounts()[0].clone();
    let name = account.business.name().as_str().to_owned();

    delete_business(&ports)
        .execute(&owner_of(&account), delete_command(&name))
        .await
        .unwrap();

    assert_events(&logs, &["account_deleted"]);
    assert!(logs.text().contains(&account.user.id().to_string()));
    assert!(!logs.text().contains(&name));
    assert_no_secrets(&logs);
}
