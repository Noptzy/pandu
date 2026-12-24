use pandu_application::area::{AreaError, ListAreaShapesUseCase};
use pandu_domain::StorageError;
use pandu_testkit::{FakeAreaShapeRepository, square_shape, thirty_square_shapes};

#[tokio::test]
async fn returns_every_shape_in_stored_order() {
    let repository = FakeAreaShapeRepository::default().with_shapes(thirty_square_shapes());
    let shapes = ListAreaShapesUseCase::new(repository)
        .execute()
        .await
        .expect("lists");
    let ids: Vec<i16> = shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(ids, (1..=30).collect::<Vec<i16>>());
}

#[tokio::test]
async fn an_empty_table_gives_an_empty_list() {
    let shapes = ListAreaShapesUseCase::new(FakeAreaShapeRepository::default())
        .execute()
        .await;
    assert_eq!(shapes, Ok(Vec::new()));
}

#[tokio::test]
async fn an_unavailable_store_becomes_an_infrastructure_error() {
    let repository = FakeAreaShapeRepository::default().with_shapes(vec![square_shape(1, "A")]);
    repository.fail_next_with(StorageError::Unavailable);
    assert_eq!(
        ListAreaShapesUseCase::new(repository).execute().await,
        Err(AreaError::Infrastructure(StorageError::Unavailable))
    );
}

#[tokio::test]
async fn corrupt_stored_data_is_passed_on_as_corrupt() {
    let repository = FakeAreaShapeRepository::default();
    repository.fail_next_with(StorageError::Corrupt("rusak".to_owned()));
    let error = ListAreaShapesUseCase::new(repository)
        .execute()
        .await
        .expect_err("fails");
    assert!(matches!(
        error,
        AreaError::Infrastructure(StorageError::Corrupt(_))
    ));
}
