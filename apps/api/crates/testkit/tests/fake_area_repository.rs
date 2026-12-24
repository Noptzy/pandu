use pandu_domain::StorageError;
use pandu_domain::area::AreaRepository;
use pandu_domain::area::Profile;
use pandu_testkit::{FakeAreaRepository, area_record, thirty_area_records};

#[tokio::test]
async fn answers_with_the_records_of_the_asked_profile() {
    let repository = FakeAreaRepository::default()
        .with_records(Profile::Coffee, thirty_area_records())
        .with_records(Profile::Eatery, vec![area_record(1, "Alfa", [0; 6])]);
    assert_eq!(
        repository.list(Profile::Coffee).await.expect("lists").len(),
        30
    );
    assert_eq!(
        repository.list(Profile::Eatery).await.expect("lists").len(),
        1
    );
}

#[tokio::test]
async fn a_profile_without_records_gives_an_empty_list() {
    let repository = FakeAreaRepository::default();
    assert_eq!(repository.list(Profile::Coffee).await, Ok(Vec::new()));
}

#[tokio::test]
async fn an_injected_failure_hits_one_call_only() {
    let repository =
        FakeAreaRepository::default().with_records(Profile::Coffee, thirty_area_records());
    repository.fail_next_with(StorageError::Unavailable);
    assert_eq!(
        repository.list(Profile::Coffee).await,
        Err(StorageError::Unavailable)
    );
    assert!(repository.list(Profile::Coffee).await.is_ok());
}

#[tokio::test]
async fn counts_every_call_including_failed_ones() {
    let repository = FakeAreaRepository::default();
    repository.fail_next_with(StorageError::Unavailable);
    repository.list(Profile::Coffee).await.expect_err("fails");
    repository.list(Profile::Coffee).await.expect("recovers");
    assert_eq!(repository.list_calls(), 2);
}

#[tokio::test]
async fn clones_share_the_same_state() {
    let repository = FakeAreaRepository::default();
    let clone = repository.clone();
    clone.list(Profile::Eatery).await.expect("lists");
    assert_eq!(repository.list_calls(), 1);
}
