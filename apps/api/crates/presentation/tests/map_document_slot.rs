use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::http::HeaderMap;
use pandu_presentation::map::document_slot::{DocumentSlot, STALE_RETRY_AFTER};
use pandu_presentation::map::static_document::StaticDocument;
use pandu_presentation::problem::ApiError;

const TTL: Duration = Duration::from_mins(10);

#[derive(Default)]
struct Builder {
    calls: AtomicUsize,
}

impl Builder {
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    async fn build(
        &self,
        slot: &DocumentSlot,
        outcome: Result<&str, ApiError>,
    ) -> Result<Arc<StaticDocument>, ApiError> {
        slot.get_or_build(TTL, || async {
            self.calls.fetch_add(1, Ordering::SeqCst);
            StaticDocument::json(&outcome?)
        })
        .await
    }
}

fn etag(document: &Arc<StaticDocument>) -> String {
    format!(
        "{:?}",
        document.respond(&HeaderMap::new()).headers()["etag"]
    )
}

#[tokio::test]
async fn a_failure_with_nothing_built_yet_is_returned_and_not_stored() {
    let (slot, builder) = (DocumentSlot::default(), Builder::default());

    let failed = builder.build(&slot, Err(ApiError::Unavailable)).await;

    assert_eq!(failed.err(), Some(ApiError::Unavailable));
    assert!(builder.build(&slot, Ok("baru")).await.is_ok());
    assert_eq!(builder.calls(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_failed_rebuild_serves_the_previous_document() {
    let (slot, builder) = (DocumentSlot::default(), Builder::default());
    let first = builder.build(&slot, Ok("lama")).await.unwrap();
    tokio::time::advance(TTL).await;

    let stale = builder
        .build(&slot, Err(ApiError::Unavailable))
        .await
        .unwrap();

    assert!(Arc::ptr_eq(&first, &stale));
    assert_eq!(builder.calls(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_stale_document_is_retried_after_a_pause_not_on_every_call() {
    let (slot, builder) = (DocumentSlot::default(), Builder::default());
    let first = builder.build(&slot, Ok("lama")).await.unwrap();
    tokio::time::advance(TTL).await;
    builder
        .build(&slot, Err(ApiError::Unavailable))
        .await
        .unwrap();

    builder.build(&slot, Ok("baru")).await.unwrap();
    assert_eq!(builder.calls(), 2);
    tokio::time::advance(STALE_RETRY_AFTER).await;
    let fresh = builder.build(&slot, Ok("baru")).await.unwrap();

    assert_eq!(builder.calls(), 3);
    assert_ne!(etag(&first), etag(&fresh));
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_build_leaves_the_slot_usable() {
    let (slot, builder) = (DocumentSlot::default(), Builder::default());

    let abandoned = tokio::time::timeout(
        Duration::from_secs(1),
        slot.get_or_build(TTL, std::future::pending),
    )
    .await;

    assert!(abandoned.is_err());
    assert!(builder.build(&slot, Ok("baru")).await.is_ok());
    assert_eq!(builder.calls(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_rebuild_keeps_the_previous_document() {
    let (slot, builder) = (DocumentSlot::default(), Builder::default());
    let first = builder.build(&slot, Ok("lama")).await.unwrap();
    tokio::time::advance(TTL).await;

    let abandoned = tokio::time::timeout(
        Duration::from_secs(1),
        slot.get_or_build(TTL, std::future::pending),
    )
    .await;
    let after = builder
        .build(&slot, Err(ApiError::Unavailable))
        .await
        .unwrap();

    assert!(abandoned.is_err());
    assert!(Arc::ptr_eq(&first, &after));
}
