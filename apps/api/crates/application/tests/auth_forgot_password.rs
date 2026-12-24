use pandu_application::auth::limits::{FORGOT_PER_EMAIL, FORGOT_PER_IP};
use pandu_application::auth::{AuthError, InvalidInput};
use pandu_domain::StorageError;
use pandu_domain::ports::EmailRequest;
use pandu_domain::user::{Email, EmailError};
use pandu_testkit::FakeRecoveryPorts;
use pandu_testkit::auth_world::EMAIL;
use pandu_testkit::recovery_world::{forgot, forgot_command, world};

async fn requested(email: &str) -> FakeRecoveryPorts {
    let (_, ports) = world();
    forgot(&ports).execute(forgot_command(email)).await.unwrap();
    ports
}

fn link_for(email: &str) -> EmailRequest {
    EmailRequest::ResetLink {
        email: Email::parse(email).unwrap(),
    }
}

#[tokio::test]
async fn a_request_is_queued_and_nothing_is_sent_or_issued_yet() {
    let ports = requested(EMAIL).await;

    assert_eq!(ports.outbox.requests(), [link_for(EMAIL)]);
    assert_eq!(ports.mailer.attempts(), 0);
    assert_eq!(ports.tokens.reset_issued(), 0);
}

#[tokio::test]
async fn an_unknown_email_is_queued_the_same_way_so_the_answer_reveals_nothing() {
    let ports = requested("tidak.ada@warung.id").await;

    assert_eq!(ports.outbox.requests(), [link_for("tidak.ada@warung.id")]);
}

#[tokio::test]
async fn a_malformed_email_is_rejected_before_any_limit_is_counted() {
    let (_, ports) = world();

    for raw in ["", "   ", "tanpa-at", "a@b", "a@@b.id", "spasi di@dalam.id"] {
        let result = forgot(&ports).execute(forgot_command(raw)).await;

        assert!(
            matches!(result, Err(AuthError::InvalidInput(ref issues)) if matches!(issues.as_slice(), [InvalidInput::Email(_)])),
            "{raw:?}"
        );
    }
    assert_eq!(ports.limiter.hits(FORGOT_PER_IP.bucket, "203.0.113.7"), 0);
    assert_eq!(ports.outbox.requests(), []);
}

#[tokio::test]
async fn an_empty_email_is_named_as_empty() {
    let (_, ports) = world();

    let result = forgot(&ports).execute(forgot_command("")).await;

    assert_eq!(
        result,
        Err(AuthError::InvalidInput(vec![InvalidInput::Email(
            EmailError::Empty
        )]))
    );
}

#[tokio::test]
async fn the_ip_limit_answers_rate_limited_and_counts_each_request() {
    let (_, ports) = world();
    for _ in 0..FORGOT_PER_IP.max_hits {
        forgot(&ports).execute(forgot_command(EMAIL)).await.unwrap();
    }

    let result = forgot(&ports).execute(forgot_command(EMAIL)).await;

    assert!(matches!(result, Err(AuthError::RateLimited { .. })));
}

#[tokio::test]
async fn the_email_limit_keeps_answering_ok_but_stops_queueing() {
    let (_, ports) = world();

    for _ in 0..=FORGOT_PER_EMAIL.max_hits {
        forgot(&ports).execute(forgot_command(EMAIL)).await.unwrap();
    }

    assert_eq!(ports.outbox.requests().len(), 5);
}

#[tokio::test]
async fn the_limits_count_per_normalised_email_not_per_spelling() {
    let (_, ports) = world();

    for spelling in [EMAIL, "RANI@kopisenja.id", " Rani@KopiSenja.id "] {
        forgot(&ports)
            .execute(forgot_command(spelling))
            .await
            .unwrap();
    }

    assert_eq!(ports.limiter.hits(FORGOT_PER_EMAIL.bucket, EMAIL), 3);
}

#[tokio::test]
async fn a_limiter_outage_fails_closed_so_nothing_is_queued_blindly() {
    let (_, ports) = world();
    ports.limiter.fail_with(StorageError::Unavailable);

    let result = forgot(&ports).execute(forgot_command(EMAIL)).await;

    assert_eq!(
        result,
        Err(AuthError::Infrastructure(StorageError::Unavailable))
    );
    assert_eq!(ports.outbox.requests(), []);
}

#[tokio::test]
async fn an_outbox_outage_is_reported_instead_of_promising_an_email() {
    let (_, ports) = world();
    ports.outbox.fail_next_with(StorageError::Unavailable);

    let result = forgot(&ports).execute(forgot_command(EMAIL)).await;

    assert_eq!(
        result,
        Err(AuthError::Infrastructure(StorageError::Unavailable))
    );
}
