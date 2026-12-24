use pandu_domain::StorageError;
use pandu_domain::area::AreaShapeRepository;
use pandu_testkit::{FakeAreaShapeRepository, square_shape, thirty_square_shapes};

#[tokio::test]
async fn answers_with_the_shapes_it_was_given() {
    let repository = FakeAreaShapeRepository::default().with_shapes(thirty_square_shapes());
    assert_eq!(repository.list().await.expect("lists").len(), 30);
}

#[tokio::test]
async fn without_shapes_it_answers_with_an_empty_list() {
    assert_eq!(
        FakeAreaShapeRepository::default().list().await,
        Ok(Vec::new())
    );
}

#[tokio::test]
async fn an_injected_failure_hits_one_call_only() {
    let repository = FakeAreaShapeRepository::default().with_shapes(vec![square_shape(1, "Alfa")]);
    repository.fail_next_with(StorageError::Unavailable);
    assert_eq!(repository.list().await, Err(StorageError::Unavailable));
    assert_eq!(repository.list().await.expect("recovers").len(), 1);
}

#[tokio::test]
async fn counts_every_call_including_failed_ones() {
    let repository = FakeAreaShapeRepository::default();
    repository.fail_next_with(StorageError::Unavailable);
    repository.list().await.expect_err("fails");
    repository.list().await.expect("recovers");
    assert_eq!(repository.list_calls(), 2);
}

#[tokio::test]
async fn clones_share_the_same_state() {
    let repository = FakeAreaShapeRepository::default();
    let clone = repository.clone();
    clone.list().await.expect("lists");
    assert_eq!(repository.list_calls(), 1);
}
