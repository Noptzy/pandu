use pandu_application::area::{AreaError, GetAreaUseCase, InvalidInput};
use pandu_domain::StorageError;
use pandu_domain::area::{FactorKey, Profile, Verdict};
use pandu_testkit::{FakeAreaRepository, FakeScoreCache, thirty_area_records};

fn use_case() -> (
    GetAreaUseCase<FakeAreaRepository, FakeScoreCache>,
    FakeAreaRepository,
    FakeScoreCache,
) {
    let repository = FakeAreaRepository::default()
        .with_records(Profile::Coffee, thirty_area_records())
        .with_records(Profile::Eatery, thirty_area_records());
    let cache = FakeScoreCache::default();
    let use_case = GetAreaUseCase::new(repository.clone(), cache.clone());
    (use_case, repository, cache)
}

#[tokio::test]
async fn returns_the_whole_detail_of_one_area() {
    let (use_case, _, _) = use_case();
    let detail = use_case.execute(30, "coffee").await.expect("found");
    assert_eq!(detail.summary.id, 30);
    assert_eq!(detail.summary.name, "Area 30");
    assert_eq!(detail.summary.rank.get(), 1);
    assert_eq!(detail.summary.score, 58);
    assert_eq!(detail.summary.verdict, Verdict::NeedsFieldCheck);
    assert_eq!(detail.population, 10_000);
    assert_eq!(detail.summary.counts.total(), 32);
    assert_eq!(detail.confidence, "Tinggi");
    assert_eq!(detail.competitors, 10);
    assert_eq!(detail.competitors_certain, 6);
    assert_eq!(detail.potential_customers, 5_000);
    assert_eq!(detail.reasons, ["alasan"]);
    assert_eq!(detail.risks, ["risiko"]);
}

#[tokio::test]
async fn lists_the_six_factors_in_domain_order() {
    let (use_case, _, _) = use_case();
    let detail = use_case.execute(10, "coffee").await.expect("found");
    let keys: Vec<FactorKey> = detail.factors.iter().map(|reading| reading.key).collect();
    assert_eq!(keys, FactorKey::ALL);
    let values: Vec<u8> = detail.factors.iter().map(|reading| reading.value).collect();
    assert_eq!(values, [30, 50, 50, 50, 50, 50]);
}

#[tokio::test]
async fn the_rank_is_the_rank_among_all_thirty_areas() {
    let (use_case, _, _) = use_case();
    let first = use_case.execute(1, "coffee").await.expect("found");
    assert_eq!(first.summary.rank.get(), 30);
    assert_eq!(first.summary.density_rank.get(), 30);
}

#[tokio::test]
async fn a_missing_id_is_not_found() {
    let (use_case, _, _) = use_case();
    for id in [0, 31, -1, i16::MAX, i16::MIN] {
        assert_eq!(
            use_case.execute(id, "coffee").await,
            Err(AreaError::NotFound(id))
        );
    }
}

#[tokio::test]
async fn an_unknown_profile_is_rejected_before_anything_is_read() {
    let (use_case, repository, _) = use_case();
    assert_eq!(
        use_case.execute(1, "bakery").await,
        Err(AreaError::InvalidInput(InvalidInput::UnknownProfile(
            "bakery".to_owned()
        )))
    );
    assert_eq!(repository.list_calls(), 0);
}

#[tokio::test]
async fn an_empty_area_table_finds_nothing() {
    let use_case = GetAreaUseCase::new(FakeAreaRepository::default(), FakeScoreCache::default());
    assert_eq!(
        use_case.execute(1, "coffee").await,
        Err(AreaError::NotFound(1))
    );
}

#[tokio::test]
async fn a_failing_repository_is_an_infrastructure_error() {
    let (use_case, repository, _) = use_case();
    repository.fail_next_with(StorageError::Corrupt("rusak".to_owned()));
    assert_eq!(
        use_case.execute(1, "coffee").await,
        Err(AreaError::Infrastructure(StorageError::Corrupt(
            "rusak".to_owned()
        )))
    );
}

#[tokio::test]
async fn a_cached_board_answers_without_the_repository() {
    let (use_case, repository, _) = use_case();
    use_case
        .execute(1, "coffee")
        .await
        .expect("fills the cache");
    use_case
        .execute(2, "coffee")
        .await
        .expect("served by cache");
    assert_eq!(repository.list_calls(), 1);
}
