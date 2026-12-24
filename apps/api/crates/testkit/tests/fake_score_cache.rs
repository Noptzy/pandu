use pandu_application::area::scoring::score_areas;
use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_domain::area::ScoredArea;
use pandu_domain::ports::ScoreCache;
use pandu_testkit::{FakeScoreCache, thirty_area_records};

fn board() -> Vec<ScoredArea> {
    score_areas(Profile::Coffee, thirty_area_records()).expect("valid records")
}

#[tokio::test]
async fn a_miss_answers_none() {
    let cache = FakeScoreCache::default();
    assert_eq!(cache.get(Profile::Coffee).await, Ok(None));
}

#[tokio::test]
async fn a_stored_board_is_returned_for_its_profile_only() {
    let cache = FakeScoreCache::default();
    cache.put(Profile::Coffee, &board()).await.expect("stores");
    assert_eq!(cache.get(Profile::Coffee).await, Ok(Some(board())));
    assert_eq!(cache.get(Profile::Eatery).await, Ok(None));
}

#[tokio::test]
async fn injected_read_and_write_failures_are_independent() {
    let cache = FakeScoreCache::default();
    cache.fail_gets_with(StorageError::Unavailable);
    assert_eq!(
        cache.get(Profile::Coffee).await,
        Err(StorageError::Unavailable)
    );
    assert_eq!(cache.put(Profile::Coffee, &board()).await, Ok(()));
    cache.fail_puts_with(StorageError::Unavailable);
    assert_eq!(
        cache.put(Profile::Eatery, &board()).await,
        Err(StorageError::Unavailable)
    );
    assert_eq!(cache.stored(Profile::Eatery), None);
}

#[tokio::test]
async fn counts_reads_and_writes() {
    let cache = FakeScoreCache::default();
    cache.get(Profile::Coffee).await.expect("reads");
    cache.put(Profile::Coffee, &board()).await.expect("writes");
    cache.get(Profile::Coffee).await.expect("reads");
    assert_eq!(cache.get_calls(), 2);
    assert_eq!(cache.put_calls(), 1);
}

#[tokio::test]
async fn clones_share_the_same_state() {
    let cache = FakeScoreCache::default();
    let clone = cache.clone();
    clone.seed(Profile::Coffee, board());
    assert_eq!(cache.stored(Profile::Coffee), Some(board()));
}
