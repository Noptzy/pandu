use crate::support::{count, run, with_owner};

#[tokio::test]
async fn a_request_starts_unattempted_and_attempts_never_go_below_zero() {
    let postgres = with_owner().await;
    run(
        &postgres,
        "INSERT INTO email_outbox (id, payload, available_at) VALUES (gen_random_uuid(), '{}', now())",
    )
    .await
    .unwrap();

    let fresh = "email_outbox WHERE attempts = 0 AND created_at IS NOT NULL";
    assert_eq!(count(&postgres, fresh).await, 1);
    assert!(
        run(&postgres, "UPDATE email_outbox SET attempts = -1")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn due_requests_are_indexed() {
    let postgres = with_owner().await;

    let index = "pg_indexes WHERE indexname = 'email_outbox_available_at_idx'";
    assert_eq!(count(&postgres, index).await, 1);
}
