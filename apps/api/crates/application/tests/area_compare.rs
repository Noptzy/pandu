use pandu_application::area::{AreaError, CompareAreasUseCase, InvalidInput};
use pandu_domain::StorageError;
use pandu_domain::area::{AreaScore, Profile, ProfileWeights};
use pandu_testkit::{FakeAreaRepository, FakeScoreCache, area_record, thirty_area_records};

fn use_case() -> (
    CompareAreasUseCase<FakeAreaRepository, FakeScoreCache>,
    FakeAreaRepository,
    FakeScoreCache,
) {
    let repository = FakeAreaRepository::default()
        .with_records(Profile::Coffee, thirty_area_records())
        .with_records(Profile::Eatery, thirty_area_records());
    let cache = FakeScoreCache::default();
    let use_case = CompareAreasUseCase::new(repository.clone(), cache.clone());
    (use_case, repository, cache)
}

#[tokio::test]
async fn compares_two_areas_in_the_order_given() {
    let (use_case, _, _) = use_case();
    let result = use_case
        .execute(&[5, 20], "coffee")
        .await
        .expect("compares");
    let names: Vec<&str> = result
        .areas
        .iter()
        .map(|area| area.summary.name.as_str())
        .collect();
    assert_eq!(names, ["Area 05", "Area 20"]);
    assert_eq!(result.profile, Profile::Coffee);
    assert_eq!(result.comparison.winner_index, 1);
    assert_eq!(result.comparison.winner_name, "Area 20");
}

#[tokio::test]
async fn compares_three_areas() {
    let (use_case, _, _) = use_case();
    let result = use_case
        .execute(&[30, 1, 15], "eatery")
        .await
        .expect("compares");
    assert_eq!(result.areas.len(), 3);
    assert_eq!(result.comparison.winner_index, 0);
    assert_eq!(result.comparison.winner_name, "Area 30");
}

#[tokio::test]
async fn the_summary_and_scores_come_from_the_domain() {
    let (use_case, _, _) = use_case();
    let result = use_case
        .execute(&[30, 1], "coffee")
        .await
        .expect("compares");
    let records = thirty_area_records();
    let weights = ProfileWeights::default_for(Profile::Coffee);
    let winner = &records[29];
    let expected_score = AreaScore::compute(&winner.facts.factors, &weights).rounded();
    assert_eq!(result.comparison.winner_score, expected_score);
    assert_eq!(result.areas[0].summary.score, expected_score);
    assert_eq!(
        result.comparison.summary,
        "Area 30 unggul dengan skor 58. Paling kuat di permintaan (90), paling lemah di kecocokan pelanggan (50)."
    );
}

#[tokio::test]
async fn a_tie_goes_to_the_area_listed_first() {
    let records = vec![
        area_record(1, "Alfa", [500_000; 6]),
        area_record(2, "Beta", [500_000; 6]),
    ];
    let repository = FakeAreaRepository::default().with_records(Profile::Coffee, records);
    let use_case = CompareAreasUseCase::new(repository, FakeScoreCache::default());
    let result = use_case.execute(&[2, 1], "coffee").await.expect("compares");
    assert_eq!(result.comparison.winner_name, "Beta");
}

#[tokio::test]
async fn fewer_than_two_or_more_than_three_ids_are_rejected() {
    let (use_case, repository, _) = use_case();
    let cases: [&[i16]; 3] = [&[], &[1], &[1, 2, 3, 4]];
    for ids in cases {
        assert_eq!(
            use_case.execute(ids, "coffee").await,
            Err(AreaError::InvalidInput(InvalidInput::AreaCount(ids.len())))
        );
    }
    assert_eq!(repository.list_calls(), 0);
}

#[tokio::test]
async fn a_repeated_id_is_rejected() {
    let (use_case, repository, _) = use_case();
    assert_eq!(
        use_case.execute(&[3, 3], "coffee").await,
        Err(AreaError::InvalidInput(InvalidInput::DuplicateArea(3)))
    );
    assert_eq!(
        use_case.execute(&[1, 2, 1], "coffee").await,
        Err(AreaError::InvalidInput(InvalidInput::DuplicateArea(1)))
    );
    assert_eq!(repository.list_calls(), 0);
}

#[tokio::test]
async fn four_ids_are_a_count_error_even_when_repeated() {
    let (use_case, _, _) = use_case();
    assert_eq!(
        use_case.execute(&[1, 1, 1, 1], "coffee").await,
        Err(AreaError::InvalidInput(InvalidInput::AreaCount(4)))
    );
}

#[tokio::test]
async fn a_missing_id_is_not_found() {
    let (use_case, _, _) = use_case();
    assert_eq!(
        use_case.execute(&[1, 99], "coffee").await,
        Err(AreaError::NotFound(99))
    );
    assert_eq!(
        use_case.execute(&[-4, 99], "coffee").await,
        Err(AreaError::NotFound(-4))
    );
}

#[tokio::test]
async fn an_unknown_profile_is_rejected_first() {
    let (use_case, repository, _) = use_case();
    assert_eq!(
        use_case.execute(&[1], "bakery").await,
        Err(AreaError::InvalidInput(InvalidInput::UnknownProfile(
            "bakery".to_owned()
        )))
    );
    assert_eq!(repository.list_calls(), 0);
}

#[tokio::test]
async fn an_empty_area_table_finds_nothing() {
    let use_case =
        CompareAreasUseCase::new(FakeAreaRepository::default(), FakeScoreCache::default());
    assert_eq!(
        use_case.execute(&[1, 2], "coffee").await,
        Err(AreaError::NotFound(1))
    );
}

#[tokio::test]
async fn two_areas_with_the_same_name_are_corrupt_data() {
    let records = vec![
        area_record(1, "Kembar", [500_000; 6]),
        area_record(2, "Kembar", [400_000; 6]),
    ];
    let repository = FakeAreaRepository::default().with_records(Profile::Coffee, records);
    let use_case = CompareAreasUseCase::new(repository, FakeScoreCache::default());
    let error = use_case
        .execute(&[1, 2], "coffee")
        .await
        .expect_err("same name");
    assert!(matches!(
        error,
        AreaError::Infrastructure(StorageError::Corrupt(_))
    ));
}

#[tokio::test]
async fn a_failing_repository_is_an_infrastructure_error() {
    let (use_case, repository, _) = use_case();
    repository.fail_next_with(StorageError::Unavailable);
    assert_eq!(
        use_case.execute(&[1, 2], "coffee").await,
        Err(AreaError::Infrastructure(StorageError::Unavailable))
    );
}

#[tokio::test]
async fn a_dead_cache_does_not_stop_the_comparison() {
    let (use_case, _, cache) = use_case();
    cache.fail_gets_with(StorageError::Unavailable);
    cache.fail_puts_with(StorageError::Unavailable);
    assert!(use_case.execute(&[1, 2], "coffee").await.is_ok());
}

#[tokio::test]
async fn a_cached_board_answers_without_the_repository() {
    let (use_case, repository, _) = use_case();
    use_case
        .execute(&[1, 2], "coffee")
        .await
        .expect("fills the cache");
    use_case
        .execute(&[3, 4], "coffee")
        .await
        .expect("served by cache");
    assert_eq!(repository.list_calls(), 1);
}
