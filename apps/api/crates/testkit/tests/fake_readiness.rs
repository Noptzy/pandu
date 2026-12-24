use pandu_application::ReadinessProbe;
use pandu_domain::StorageError;
use pandu_testkit::FakeReadiness;

#[tokio::test]
async fn it_is_down_until_it_is_told_to_be_ready() {
    let probe = FakeReadiness::default();

    assert_eq!(probe.ready().await, Err(StorageError::Unavailable));

    probe.become_ready();

    assert_eq!(probe.ready().await, Ok(()));
}
