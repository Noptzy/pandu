use std::pin::pin;
use std::time::Duration;

use pandu_application::auth::Delivery;
use pandu_domain::StorageError;
use tokio::{select, time::sleep};
use tracing::error;

pub const IDLE_PAUSE: Duration = Duration::from_secs(1);
pub const TROUBLE_PAUSE: Duration = Duration::from_secs(5);

pub async fn deliver_until(
    stop: impl Future<Output = ()>,
    deliver_next: impl AsyncFn() -> Result<Delivery, StorageError>,
) {
    let mut stop = pin!(stop);
    loop {
        let pause = pause_after(deliver_next().await);
        select! {
            biased;
            () = &mut stop => return,
            () = sleep(pause) => {}
        }
    }
}

fn pause_after(outcome: Result<Delivery, StorageError>) -> Duration {
    match outcome {
        Ok(Delivery::Idle) => IDLE_PAUSE,
        Ok(Delivery::Finished | Delivery::Postponed | Delivery::Dropped) => Duration::ZERO,
        Err(cause) => {
            error!(%cause, "antrean email tidak bisa dibaca");
            TROUBLE_PAUSE
        }
    }
}
