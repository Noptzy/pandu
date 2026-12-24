#![cfg(feature = "integration")]

#[path = "common/valkey_keys.rs"]
mod valkey_keys;

use std::time::Duration;

use chrono::{NaiveDate, TimeZone, Utc};
use fred::prelude::{Client, ClientLike, Config, KeysInterface};
use pandu_domain::StorageError;
use pandu_domain::ports::{ImportStore, PendingImport};
use pandu_domain::sales::SaleFacts;
use pandu_infrastructure::cache::{ValkeyImportStore, import_key};
use pandu_testkit::{TestValkey, start_valkey};
use uuid::Uuid;
use valkey_keys::all_keys;

const TTL: Duration = Duration::from_mins(15);
const BUSINESS: Uuid = Uuid::from_u128(1);
const STRANGER: Uuid = Uuid::from_u128(2);

async fn started() -> (TestValkey, Client, ValkeyImportStore) {
    let valkey = start_valkey().await.expect("valkey container starts");
    let client = Client::new(
        Config::from_url(&valkey.url).expect("a valid url"),
        None,
        None,
        None,
    );
    client.init().await.expect("client connects");
    let store = ValkeyImportStore::new(client.clone());
    (valkey, client, store)
}

fn pending(quantity: u32) -> PendingImport {
    PendingImport {
        rows: vec![SaleFacts {
            menu_item_id: Uuid::from_u128(9),
            date: NaiveDate::from_ymd_opt(2026, 12, 17).unwrap(),
            quantity,
            revenue: 24_000,
        }],
        expires_at: Utc.with_ymd_and_hms(2026, 12, 18, 9, 15, 0).unwrap(),
    }
}

#[tokio::test]
async fn a_token_works_once_and_only_for_its_business() {
    let (_valkey, _client, store) = started().await;
    let token = store.put(BUSINESS, &pending(1), TTL).await.unwrap();

    assert_eq!(store.take(STRANGER, &token).await, Ok(None));
    assert_eq!(store.take(BUSINESS, "tebakan").await, Ok(None));
    assert_eq!(store.take(BUSINESS, &token).await, Ok(Some(pending(1))));
    assert_eq!(store.take(BUSINESS, &token).await, Ok(None));
}

#[tokio::test]
async fn one_preview_per_business_that_expires_and_hides_its_token() {
    let (_valkey, client, store) = started().await;

    let old = store.put(BUSINESS, &pending(1), TTL).await.unwrap();
    let new = store.put(BUSINESS, &pending(2), TTL).await.unwrap();

    assert_ne!(old, new);
    assert!(new.len() >= 40, "{new}");
    assert_eq!(all_keys(&client).await, [import_key(BUSINESS)]);
    let left: i64 = client.pttl(import_key(BUSINESS)).await.unwrap();
    assert!((890_000..=900_000).contains(&left), "{left}");
    let stored: String =
        fred::prelude::HashesInterface::hget(&client, import_key(BUSINESS), "token")
            .await
            .unwrap();
    assert_ne!(stored, new);
    assert_eq!(store.take(BUSINESS, &old).await, Ok(None));
    assert_eq!(store.take(BUSINESS, &new).await, Ok(Some(pending(2))));
}

#[tokio::test]
async fn restore_gives_a_token_back_but_never_over_a_newer_preview() {
    let (_valkey, _client, store) = started().await;
    let token = store.put(BUSINESS, &pending(1), TTL).await.unwrap();
    store.take(BUSINESS, &token).await.unwrap();

    store
        .restore(BUSINESS, &token, &pending(1), TTL)
        .await
        .unwrap();
    assert_eq!(store.take(BUSINESS, &token).await, Ok(Some(pending(1))));

    let newer = store.put(BUSINESS, &pending(2), TTL).await.unwrap();
    store
        .restore(BUSINESS, &token, &pending(1), TTL)
        .await
        .unwrap();
    assert_eq!(store.take(BUSINESS, &token).await, Ok(None));
    assert_eq!(store.take(BUSINESS, &newer).await, Ok(Some(pending(2))));
}

#[tokio::test]
async fn a_preview_disappears_when_its_time_is_up() {
    let (_valkey, _client, store) = started().await;
    let token = store
        .put(BUSINESS, &pending(1), Duration::from_millis(50))
        .await
        .unwrap();

    tokio::time::sleep(Duration::from_millis(300)).await;

    assert_eq!(store.take(BUSINESS, &token).await, Ok(None));
}

#[tokio::test]
async fn a_stopped_server_is_unavailable() {
    let (valkey, _client, store) = started().await;
    valkey.stop().await.unwrap();

    assert_eq!(
        store.put(BUSINESS, &pending(1), TTL).await,
        Err(StorageError::Unavailable)
    );
}
