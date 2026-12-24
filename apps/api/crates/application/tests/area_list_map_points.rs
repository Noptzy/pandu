use pandu_application::area::{AreaError, ListMapPointsUseCase};
use pandu_domain::StorageError;
use pandu_domain::area::MapPoints;
use pandu_testkit::{FakeMapPointRepository, sample_map_points};

#[tokio::test]
async fn returns_both_layers_exactly_as_stored() {
    let repository = FakeMapPointRepository::default().with_points(sample_map_points());
    let points = ListMapPointsUseCase::new(repository)
        .execute()
        .await
        .expect("lists");
    assert_eq!(points, sample_map_points());
}

#[tokio::test]
async fn empty_layers_are_a_valid_answer() {
    let points = ListMapPointsUseCase::new(FakeMapPointRepository::default())
        .execute()
        .await
        .expect("lists");
    assert_eq!(
        points,
        MapPoints {
            fnb_points: Vec::new(),
            crowd_pullers: Vec::new()
        }
    );
}

#[tokio::test]
async fn an_unavailable_store_becomes_an_infrastructure_error() {
    let repository = FakeMapPointRepository::default();
    repository.fail_next_with(StorageError::Unavailable);
    assert_eq!(
        ListMapPointsUseCase::new(repository).execute().await,
        Err(AreaError::Infrastructure(StorageError::Unavailable))
    );
}

#[tokio::test]
async fn corrupt_stored_data_is_passed_on_as_corrupt() {
    let repository = FakeMapPointRepository::default();
    repository.fail_next_with(StorageError::Corrupt("rusak".to_owned()));
    let error = ListMapPointsUseCase::new(repository)
        .execute()
        .await
        .expect_err("fails");
    assert!(matches!(
        error,
        AreaError::Infrastructure(StorageError::Corrupt(_))
    ));
}

#[tokio::test]
async fn every_call_reads_the_store_again() {
    let repository = FakeMapPointRepository::default();
    let use_case = ListMapPointsUseCase::new(repository.clone());
    use_case.execute().await.expect("first");
    use_case.execute().await.expect("second");
    assert_eq!(repository.list_calls(), 2);
}
