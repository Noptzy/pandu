use pandu_application::watchlist::area_lookup::AreaLookup;
use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_testkit::{FakeAreaRepository, FakeScoreCache, thirty_area_records};

#[tokio::test]
async fn the_board_is_scored_and_ranked() {
    let areas = FakeAreaRepository::default().with_records(Profile::Coffee, thirty_area_records());
    let lookup = AreaLookup::new(areas, FakeScoreCache::default());

    let board = lookup.board(Profile::Coffee).await.unwrap();

    assert_eq!(board.len(), 30);
    assert_eq!(board[0].rank.get(), 1);
}

#[tokio::test]
async fn a_storage_failure_stays_a_storage_failure() {
    let areas = FakeAreaRepository::default();
    areas.fail_next_with(StorageError::Unavailable);
    let lookup = AreaLookup::new(areas, FakeScoreCache::default());

    let outcome = lookup.board(Profile::Coffee).await;

    assert_eq!(outcome.unwrap_err(), StorageError::Unavailable);
}
