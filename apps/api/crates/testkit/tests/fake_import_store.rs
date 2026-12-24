use std::time::Duration;

use chrono::Utc;
use pandu_domain::ports::{ImportStore, PendingImport};
use pandu_testkit::FakeImportStore;
use uuid::Uuid;

#[tokio::test]
async fn a_token_works_once_and_restore_does_not_replace_a_newer_preview() {
    let store = FakeImportStore::default();
    let business = Uuid::from_u128(1);
    let pending = PendingImport {
        rows: Vec::new(),
        expires_at: Utc::now(),
    };
    let time_to_live = Duration::from_secs(1);

    let first = store.put(business, &pending, time_to_live).await.unwrap();
    assert_eq!(store.take(business, "lain").await, Ok(None));
    assert_eq!(
        store.take(business, &first).await,
        Ok(Some(pending.clone()))
    );
    let second = store.put(business, &pending, time_to_live).await.unwrap();
    store
        .restore(business, &first, &pending, time_to_live)
        .await
        .unwrap();

    assert_ne!(first, second);
    assert_eq!(store.preview_of(business).unwrap().token, second);
}
