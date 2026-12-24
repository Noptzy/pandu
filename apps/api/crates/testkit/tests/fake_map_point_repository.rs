use pandu_domain::StorageError;
use pandu_domain::area::{MapPointRepository, MapPoints};
use pandu_testkit::{FakeMapPointRepository, sample_map_points};

#[tokio::test]
async fn answers_with_the_points_it_was_given() {
    let repository = FakeMapPointRepository::default().with_points(sample_map_points());
    assert_eq!(repository.list().await.expect("lists"), sample_map_points());
}

#[tokio::test]
async fn without_points_it_answers_with_empty_layers() {
    let points = FakeMapPointRepository::default()
        .list()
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
async fn replaced_points_are_seen_by_every_clone() {
    let repository = FakeMapPointRepository::default();
    let clone = repository.clone();
    repository.replace_points(sample_map_points());
    assert_eq!(clone.list().await.expect("lists").fnb_points.len(), 3);
}

#[tokio::test]
async fn an_injected_failure_hits_one_call_only() {
    let repository = FakeMapPointRepository::default().with_points(sample_map_points());
    repository.fail_next_with(StorageError::Unavailable);
    assert_eq!(repository.list().await, Err(StorageError::Unavailable));
    assert!(repository.list().await.is_ok());
}

#[tokio::test]
async fn counts_every_call_including_failed_ones() {
    let repository = FakeMapPointRepository::default();
    repository.fail_next_with(StorageError::Corrupt("rusak".to_owned()));
    repository.list().await.expect_err("fails");
    repository.list().await.expect("recovers");
    assert_eq!(repository.list_calls(), 2);
}
