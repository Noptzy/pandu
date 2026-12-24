use pandu_application::area::{AreaCatalog, AreaError, AreaUseCases, InvalidInput};
use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_testkit::{FakeAreaRepository, FakeScoreCache, thirty_area_records};

fn catalog() -> (
    AreaUseCases<FakeAreaRepository, FakeScoreCache>,
    FakeAreaRepository,
) {
    let repository = FakeAreaRepository::default()
        .with_records(Profile::Coffee, thirty_area_records())
        .with_records(Profile::Eatery, thirty_area_records());
    (
        AreaUseCases::new(repository.clone(), FakeScoreCache::default()),
        repository,
    )
}

#[tokio::test]
async fn list_get_and_compare_answer_through_the_trait_object() {
    let (catalog, _) = catalog();
    let catalog: &dyn AreaCatalog = &catalog;

    assert_eq!(catalog.list("coffee").await.unwrap().len(), 30);
    assert_eq!(
        catalog.get(30, "coffee").await.unwrap().summary.rank.get(),
        1
    );
    let comparison = catalog.compare(&[30, 1], "coffee").await.unwrap();
    assert_eq!(comparison.comparison.winner_name, "Area 30");
}

#[tokio::test]
async fn the_three_operations_share_one_score_board_per_profile() {
    let (catalog, repository) = catalog();

    catalog.list("coffee").await.unwrap();
    catalog.get(1, "coffee").await.unwrap();
    catalog.compare(&[1, 2], "coffee").await.unwrap();

    assert_eq!(repository.list_calls(), 1);
}

#[tokio::test]
async fn each_profile_is_read_separately() {
    let (catalog, repository) = catalog();

    catalog.list("coffee").await.unwrap();
    catalog.list("eatery").await.unwrap();

    assert_eq!(repository.list_calls(), 2);
}

#[tokio::test]
async fn use_case_errors_pass_through_unchanged() {
    let (catalog, repository) = catalog();

    assert_eq!(
        catalog.list("tea").await,
        Err(AreaError::InvalidInput(InvalidInput::UnknownProfile(
            "tea".to_owned()
        )))
    );
    assert_eq!(
        catalog.get(99, "coffee").await,
        Err(AreaError::NotFound(99))
    );
    assert_eq!(
        catalog.compare(&[1], "coffee").await,
        Err(AreaError::InvalidInput(InvalidInput::AreaCount(1)))
    );
    repository.fail_next_with(StorageError::Unavailable);
    assert_eq!(
        catalog.list("eatery").await,
        Err(AreaError::Infrastructure(StorageError::Unavailable))
    );
}
