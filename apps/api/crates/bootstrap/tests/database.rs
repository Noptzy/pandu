use std::time::Duration;

use pandu_bootstrap::database::connect;
use pandu_bootstrap::error::BootstrapError;

const SHORT_TIMEOUT: Duration = Duration::from_millis(500);

#[tokio::test]
async fn rejects_a_malformed_url() {
    let error = connect("not-a-url", SHORT_TIMEOUT)
        .await
        .expect_err("malformed url fails");
    assert!(matches!(error, BootstrapError::Database(_)));
}

#[tokio::test]
async fn rejects_an_empty_url() {
    assert!(connect("", SHORT_TIMEOUT).await.is_err());
}

#[tokio::test]
async fn fails_when_nothing_listens_on_the_port() {
    let error = connect("postgres://postgres:x@127.0.0.1:1/postgres", SHORT_TIMEOUT)
        .await
        .expect_err("unreachable database fails");
    assert!(matches!(error, BootstrapError::Database(_)));
}
