use crate::support::{BUSINESS, count, run, with_owner};

const KEY: &str = "00000000-0000-0000-0000-0000000000f1";

fn claim(business: &str) -> String {
    format!(
        "INSERT INTO idempotency_key (business_id, key, request_hash, created_at) VALUES ('{business}', '{KEY}', 'abc', now())"
    )
}

#[tokio::test]
async fn a_key_is_kept_once_per_business_and_leaves_with_it() {
    let postgres = with_owner().await;
    run(&postgres, &claim(BUSINESS)).await.unwrap();

    assert!(run(&postgres, &claim(BUSINESS)).await.is_err());
    assert!(run(&postgres, &claim(KEY)).await.is_err());
    run(&postgres, "DELETE FROM business").await.unwrap();
    assert_eq!(count(&postgres, "idempotency_key").await, 0);
}
