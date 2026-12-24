use crate::support::{USER, count, run, with_owner};

fn session(token_hash: &str, user: &str) -> String {
    format!(
        "INSERT INTO session (token_hash, user_id, issued_at, last_active_at) VALUES ('{token_hash}', '{user}', now(), now())"
    )
}

#[tokio::test]
async fn digests_are_unique_full_length_and_belong_to_a_user() {
    let postgres = with_owner().await;
    let digest = "a".repeat(64);
    run(&postgres, &session(&digest, USER)).await.unwrap();

    for sql in [
        session(&digest, USER),
        session("pendek", USER),
        session(&"b".repeat(64), "00000000-0000-0000-0000-000000000009"),
    ] {
        assert!(run(&postgres, &sql).await.is_err(), "{sql}");
    }
}

#[tokio::test]
async fn sessions_leave_with_their_user() {
    let postgres = with_owner().await;
    run(&postgres, &session(&"a".repeat(64), USER))
        .await
        .unwrap();

    run(&postgres, "DELETE FROM \"user\"").await.unwrap();

    assert_eq!(count(&postgres, "session").await, 0);
}
