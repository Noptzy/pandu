use pandu_application::area::{AreaError, InvalidInput, ListAreasUseCase};
use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_testkit::{
    FakeAreaRepository, FakeScoreCache, golden_scores, seed_area_records, thirty_area_records,
};

fn use_case() -> (
    ListAreasUseCase<FakeAreaRepository, FakeScoreCache>,
    FakeAreaRepository,
    FakeScoreCache,
) {
    let repository = FakeAreaRepository::default()
        .with_records(Profile::Coffee, thirty_area_records())
        .with_records(Profile::Eatery, thirty_area_records());
    let cache = FakeScoreCache::default();
    let use_case = ListAreasUseCase::new(repository.clone(), cache.clone());
    (use_case, repository, cache)
}

fn seeded_use_case() -> ListAreasUseCase<FakeAreaRepository, FakeScoreCache> {
    let repository = Profile::ALL
        .into_iter()
        .fold(FakeAreaRepository::default(), |repository, profile| {
            repository.with_records(profile, seed_area_records(profile))
        });
    ListAreasUseCase::new(repository, FakeScoreCache::default())
}

#[tokio::test]
async fn lists_thirty_areas_from_rank_one_to_thirty() {
    let (use_case, _, _) = use_case();
    let areas = use_case.execute("coffee").await.expect("lists");
    let ranks: Vec<u8> = areas.iter().map(|area| area.rank.get()).collect();
    assert_eq!(ranks, (1..=30).collect::<Vec<u8>>());
    assert_eq!(areas[0].id, 30);
    assert_eq!(areas[0].name, "Area 30");
    assert_eq!(areas[0].rank.class(), 4);
    assert_eq!(areas[29].rank.class(), 0);
}

#[tokio::test]
async fn both_known_profiles_are_accepted() {
    let (use_case, _, _) = use_case();
    for profile in Profile::ALL {
        let areas = use_case.execute(profile.as_str()).await.expect("lists");
        assert_eq!(areas.len(), 30);
    }
}

#[tokio::test]
async fn the_second_call_is_served_from_the_cache() {
    let (use_case, repository, cache) = use_case();
    let first = use_case.execute("coffee").await.expect("first call");
    let second = use_case.execute("coffee").await.expect("second call");
    assert_eq!(first, second);
    assert_eq!(repository.list_calls(), 1);
    assert_eq!(cache.get_calls(), 2);
}

#[tokio::test]
async fn an_unknown_profile_is_rejected_before_anything_is_read() {
    let (use_case, repository, cache) = use_case();
    for profile in [
        "bakery", "", " coffee", "Coffee", "coffee ", "kopi", "%", "😀",
    ] {
        let error = use_case
            .execute(profile)
            .await
            .expect_err("unknown profile");
        assert_eq!(
            error,
            AreaError::InvalidInput(InvalidInput::UnknownProfile(profile.to_owned()))
        );
    }
    assert_eq!(repository.list_calls(), 0);
    assert_eq!(cache.get_calls(), 0);
}

#[tokio::test]
async fn an_empty_area_table_gives_an_empty_list() {
    let use_case = ListAreasUseCase::new(FakeAreaRepository::default(), FakeScoreCache::default());
    assert_eq!(use_case.execute("coffee").await, Ok(Vec::new()));
}

#[tokio::test]
async fn a_failing_repository_is_an_infrastructure_error() {
    let (use_case, repository, _) = use_case();
    repository.fail_next_with(StorageError::Unavailable);
    assert_eq!(
        use_case.execute("coffee").await,
        Err(AreaError::Infrastructure(StorageError::Unavailable))
    );
}

#[tokio::test]
async fn a_dead_cache_does_not_stop_the_list() {
    let (use_case, _, cache) = use_case();
    cache.fail_gets_with(StorageError::Unavailable);
    cache.fail_puts_with(StorageError::Unavailable);
    assert_eq!(use_case.execute("eatery").await.expect("lists").len(), 30);
}

#[tokio::test]
async fn the_seed_ranks_and_scores_match_the_golden_scores_of_both_profiles() {
    let use_case = seeded_use_case();
    for profile in Profile::ALL {
        let areas = use_case.execute(profile.as_str()).await.expect("lists");
        let golden = golden_scores(profile);
        assert_eq!(areas.len(), golden.len());
        for expected in golden {
            let area = areas
                .iter()
                .find(|area| area.id == expected.id)
                .expect("every golden area is listed");
            assert_eq!(
                area.rank.get(),
                expected.rank,
                "{} {}",
                profile.as_str(),
                area.name
            );
            assert!(
                area.score.abs_diff(expected.score) <= 1,
                "{} {}",
                profile.as_str(),
                area.name
            );
        }
    }
}

#[tokio::test]
async fn kiaracondong_is_the_best_area_for_a_coffee_shop() {
    let areas = seeded_use_case().execute("coffee").await.expect("lists");
    assert_eq!(areas[0].name, "Kiaracondong");
    assert_eq!(areas[0].rank.get(), 1);
}

#[tokio::test]
async fn bandung_wetan_is_the_densest_area_in_both_profiles() {
    let use_case = seeded_use_case();
    for profile in Profile::ALL {
        let areas = use_case.execute(profile.as_str()).await.expect("lists");
        let densest = areas
            .iter()
            .find(|area| area.density_rank.get() == 1)
            .expect("one area is densest");
        assert_eq!(densest.name, "Bandung Wetan");
    }
}
