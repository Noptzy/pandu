use std::time::Duration;

use pandu_infrastructure::shutdown;
use tokio::time::timeout;

#[tokio::test]
async fn signal_stays_pending_while_nothing_is_sent() {
    let outcome = timeout(Duration::from_millis(150), shutdown::signal()).await;

    assert!(outcome.is_err());
}
