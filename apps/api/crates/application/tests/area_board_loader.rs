use pandu_application::area::AreaError;
use pandu_application::area::scoring::score_areas;
use pandu_application::area::use_cases::board_loader::BoardLoader;
use pandu_domain::StorageError;
use pandu_domain::area::{Profile, ScoredArea};
use pandu_testkit::{FakeAreaRepository, FakeScoreCache, THIRTY, area_record, thirty_area_records};

fn fixtures() -> (FakeAreaRepository, FakeScoreCache) {
    let repository = FakeAreaRepository::default()
        .with_records(Profile::Coffee, thirty_area_records())
        .with_records(Profile::Eatery, thirty_area_records());
    (repository, FakeScoreCache::default())
}

fn loader(
    repository: &FakeAreaRepository,
    cache: &FakeScoreCache,
) -> BoardLoader<FakeAreaRepository, FakeScoreCache> {
    BoardLoader::new(repository.clone(), cache.clone())
}

fn scored(records: Vec<pandu_domain::area::AreaRecord>) -> Vec<ScoredArea> {
    score_areas(Profile::Coffee, records).expect("valid records")
}

#[tokio::test]
async fn a_miss_reads_the_repository_and_stores_the_scored_board() {
    let (repository, cache) = fixtures();
    let board = loader(&repository, &cache)
        .load(Profile::Coffee)
        .await
        .expect("loads");
    assert_eq!(board.len(), usize::try_from(THIRTY).expect("small"));
    assert_eq!(repository.list_calls(), 1);
    assert_eq!(cache.get_calls(), 1);
    assert_eq!(cache.put_calls(), 1);
    assert_eq!(cache.stored(Profile::Coffee), Some(board));
}

#[tokio::test]
async fn a_hit_is_returned_without_touching_the_repository() {
    let (repository, cache) = fixtures();
    let loader = loader(&repository, &cache);
    let first = loader.load(Profile::Coffee).await.expect("first load");
    let second = loader.load(Profile::Coffee).await.expect("second load");
    assert_eq!(first, second);
    assert_eq!(repository.list_calls(), 1);
    assert_eq!(cache.put_calls(), 1);
}

#[tokio::test]
async fn a_hit_is_returned_exactly_as_it_was_stored() {
    let (repository, cache) = fixtures();
    let stored = scored(vec![area_record(9, "Tersimpan", [100_000; 6])]);
    cache.seed(Profile::Coffee, stored.clone());
    let board = loader(&repository, &cache)
        .load(Profile::Coffee)
        .await
        .expect("loads");
    assert_eq!(board, stored);
    assert_eq!(repository.list_calls(), 0);
}

#[tokio::test]
async fn each_profile_has_its_own_cache_entry() {
    let (repository, cache) = fixtures();
    let loader = loader(&repository, &cache);
    loader.load(Profile::Coffee).await.expect("coffee loads");
    loader.load(Profile::Eatery).await.expect("eatery loads");
    assert_eq!(repository.list_calls(), 2);
    assert!(cache.stored(Profile::Coffee).is_some());
    assert!(cache.stored(Profile::Eatery).is_some());
}

#[tokio::test]
async fn a_failing_cache_read_falls_back_to_the_repository() {
    let (repository, cache) = fixtures();
    cache.fail_gets_with(StorageError::Unavailable);
    let board = loader(&repository, &cache)
        .load(Profile::Coffee)
        .await
        .expect("still loads");
    assert_eq!(board.len(), 30);
    assert_eq!(repository.list_calls(), 1);
}

#[tokio::test]
async fn a_corrupt_cache_entry_is_treated_as_a_miss() {
    let (repository, cache) = fixtures();
    cache.fail_gets_with(StorageError::Corrupt("rusak".to_owned()));
    let board = loader(&repository, &cache)
        .load(Profile::Coffee)
        .await
        .expect("still loads");
    assert_eq!(board.len(), 30);
}

#[tokio::test]
async fn a_failing_cache_write_still_returns_the_board() {
    let (repository, cache) = fixtures();
    cache.fail_puts_with(StorageError::Unavailable);
    let board = loader(&repository, &cache)
        .load(Profile::Coffee)
        .await
        .expect("still loads");
    assert_eq!(board.len(), 30);
    assert_eq!(cache.put_calls(), 1);
    assert_eq!(cache.stored(Profile::Coffee), None);
}

#[tokio::test]
async fn an_empty_repository_gives_an_empty_board_that_is_not_cached() {
    let repository = FakeAreaRepository::default();
    let cache = FakeScoreCache::default();
    let board = loader(&repository, &cache)
        .load(Profile::Coffee)
        .await
        .expect("loads");
    assert_eq!(board.len(), 0);
    assert_eq!(cache.put_calls(), 0);
}

#[tokio::test]
async fn a_failing_repository_is_an_infrastructure_error_and_caches_nothing() {
    let (repository, cache) = fixtures();
    repository.fail_next_with(StorageError::Unavailable);
    let error = loader(&repository, &cache)
        .load(Profile::Coffee)
        .await
        .expect_err("repository is down");
    assert_eq!(error, AreaError::Infrastructure(StorageError::Unavailable));
    assert_eq!(cache.put_calls(), 0);
}

#[tokio::test]
async fn a_repository_that_recovers_is_read_again() {
    let (repository, cache) = fixtures();
    let loader = loader(&repository, &cache);
    repository.fail_next_with(StorageError::Unavailable);
    assert!(loader.load(Profile::Coffee).await.is_err());
    assert_eq!(
        loader.load(Profile::Coffee).await.expect("recovers").len(),
        30
    );
    assert_eq!(repository.list_calls(), 2);
}

#[tokio::test]
async fn corrupt_repository_data_is_reported_and_not_cached() {
    let mut records = thirty_area_records();
    records[0].area_km2_scaled = 0;
    let repository = FakeAreaRepository::default().with_records(Profile::Coffee, records);
    let cache = FakeScoreCache::default();
    let error = loader(&repository, &cache)
        .load(Profile::Coffee)
        .await
        .expect_err("zero area");
    assert!(matches!(
        error,
        AreaError::Infrastructure(StorageError::Corrupt(_))
    ));
    assert_eq!(cache.put_calls(), 0);
}
